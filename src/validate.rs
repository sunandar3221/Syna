use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::SynaError;
use crate::lang::Language;

/// Run the native interpreter/checker (if installed on the system) to strictly
/// validate source syntax before transpiling. Returns `Ok(())` if the native
/// tool is not installed so Syna's own parser/validator still handles it.
pub fn native_syntax_check(source: &str, lang: Language) -> Result<(), SynaError> {
    let ext = lang.extension();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("syna_check_{}_{}.{}", std::process::id(), stamp, ext));

    if fs::write(&tmp, source).is_err() {
        return Ok(());
    }

    let result = match lang {
        Language::Python => run_checker(
            "python3",
            &[
                "-c",
                "import ast, sys; ast.parse(open(sys.argv[1], encoding='utf-8').read())",
                &tmp.to_string_lossy(),
            ],
            lang,
        )
        .unwrap_or(Ok(())),
        Language::JavaScript => {
            run_checker("node", &["--check", &tmp.to_string_lossy()], lang).unwrap_or(Ok(()))
        }
        Language::Lua => {
            let script = "local f, err = loadfile(arg[1]); if not f then io.stderr:write(err .. '\\n'); os.exit(1) end";
            let res = run_checker("lua5.4", &["-e", script, &tmp.to_string_lossy()], lang);
            match res {
                Some(r) => r,
                None => run_checker("lua", &["-e", script, &tmp.to_string_lossy()], lang)
                    .unwrap_or(Ok(())),
            }
        }
        Language::Rust | Language::Luai | Language::Fasthon => Ok(()),
    };

    let _ = fs::remove_file(&tmp);
    result
}

fn run_checker(bin: &str, args: &[&str], lang: Language) -> Option<Result<(), SynaError>> {
    match Command::new(bin).args(args).output() {
        Ok(out) => {
            if out.status.success() {
                Some(Ok(()))
            } else {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let detail = if !stderr.is_empty() { stderr } else { stdout };
                Some(Err(SynaError::new(format!(
                    "Syntax error in {} source (rejected):\n{}",
                    lang.display_name(),
                    detail
                ))))
            }
        }
        Err(_) => None,
    }
}
