use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process;

use syna::{check, transpile_directory, transpile_with_options, Language, TranspileOptions};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "\
Syna {} - Universal 100%-faithful source-to-source transpiler

USAGE:
    syna <input_file> -t <target> [-f <source>] [-o <output_file>] [--check] [--ast]
    syna <input_dir>  -t <target> [-f <source>] [-o <output_dir>]  [--check]
    syna -f <source> -t <target>
    syna languages

OPTIONS:
    -f, --from <lang>     Source language (auto-detected from file extension)
    -t, --to <lang>       Target language (required for transpilation)
    -o, --output <path>   Output file or directory
    --check               Parse and validate input without emitting code
    --ast                 Print the parsed intermediate representation
    --no-native-check     Skip native interpreter syntax pre-check
    --allow-undefined     Allow undefined variable references as warnings
    -V, --version         Print version information
    -h, --help            Print this help message

SUPPORTED LANGUAGES:
    lua, python (py), javascript (js), rust (rs), luai, fasthon (fsn)",
        VERSION
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        process::exit(1);
    }

    let mut input_path: Option<PathBuf> = None;
    let mut output_path: Option<PathBuf> = None;
    let mut from_lang: Option<Language> = None;
    let mut to_lang: Option<Language> = None;
    let mut do_check = false;
    let mut show_ast = false;
    let mut native_check = true;
    let mut allow_undefined = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("syna {}", VERSION);
                return;
            }
            "languages" => {
                println!("Officially supported languages:");
                for lang in Language::ALL {
                    println!("  - {} (.{})", lang.display_name(), lang.extension());
                }
                return;
            }
            "-f" | "--from" => {
                i += 1;
                let val = args.get(i).unwrap_or_else(|| fatal("Missing value for --from"));
                from_lang = Some(
                    Language::from_name(val)
                        .unwrap_or_else(|| fatal(&format!("Unsupported source language: '{}'", val))),
                );
            }
            "-t" | "--to" => {
                i += 1;
                let val = args.get(i).unwrap_or_else(|| fatal("Missing value for --to"));
                to_lang = Some(
                    Language::from_name(val)
                        .unwrap_or_else(|| fatal(&format!("Unsupported target language: '{}'", val))),
                );
            }
            "-o" | "--output" => {
                i += 1;
                let val = args.get(i).unwrap_or_else(|| fatal("Missing value for --output"));
                output_path = Some(PathBuf::from(val));
            }
            "--check" => do_check = true,
            "--ast" => show_ast = true,
            "--no-native-check" => native_check = false,
            "--allow-undefined" => allow_undefined = true,
            other if other.starts_with('-') => {
                fatal(&format!("Unknown option: '{}'", other));
            }
            path => {
                if input_path.is_some() {
                    fatal(&format!("Unexpected extra argument: '{}'", path));
                }
                input_path = Some(PathBuf::from(path));
            }
        }
        i += 1;
    }

    // Whole-project directory conversion mode
    if let Some(ref dir) = input_path {
        if dir.is_dir() {
            if do_check {
                match transpile_directory(
                    dir,
                    dir,
                    from_lang,
                    to_lang.unwrap_or(Language::Rust),
                    true,
                ) {
                    Ok(report) => {
                        println!("OK: checked {} source file(s)", report.converted);
                    }
                    Err(e) => fatal(&format!("Project check error: {}", e)),
                }
                return;
            }
            let to = to_lang
                .unwrap_or_else(|| fatal("Missing target language. Specify it with -t <lang>."));
            let out_dir = output_path.unwrap_or_else(|| {
                let name = dir
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "syna_out".to_string());
                let parent = dir.parent().unwrap_or_else(|| std::path::Path::new("."));
                parent.join(format!("{}_{}", name, to.extension()))
            });
            match transpile_directory(dir, &out_dir, from_lang, to, false) {
                Ok(report) => {
                    println!(
                        "Done: converted {} file(s), copied {} asset(s) -> {}",
                        report.converted,
                        report.copied,
                        report.output_dir.display()
                    );
                }
                Err(e) => fatal(&format!("Project transpile error: {}", e)),
            }
            return;
        }
    }

    let source = if let Some(ref path) = input_path {
        if from_lang.is_none() {
            from_lang = Language::from_path(path);
        }
        fs::read_to_string(path)
            .unwrap_or_else(|e| fatal(&format!("Failed to read '{}': {}", path.display(), e)))
    } else {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .unwrap_or_else(|e| fatal(&format!("Failed to read stdin: {}", e)));
        buf
    };

    let from = from_lang.unwrap_or_else(|| {
        fatal("Could not determine source language. Specify it with -f <lang>.")
    });

    if do_check || show_ast {
        match check(&source, from) {
            Ok(prog) => {
                if show_ast {
                    println!("{:#?}", prog);
                } else {
                    println!("OK: {} ({} top-level statements)", from, prog.items.len());
                }
            }
            Err(e) => fatal(&format!("Parse error: {}", e)),
        }
        return;
    }

    let to = to_lang.unwrap_or_else(|| fatal("Missing target language. Specify it with -t <lang>."));

    let opts = TranspileOptions {
        native_check,
        allow_undefined,
    };
    match transpile_with_options(&source, from, to, &opts) {
        Ok((result, warnings)) => {
            for w in warnings {
                eprintln!("syna warning: {}", w);
            }
            if let Some(ref out) = output_path {
                fs::write(out, &result)
                    .unwrap_or_else(|e| fatal(&format!("Failed to write '{}': {}", out.display(), e)));
            } else {
                print!("{}", result);
            }
        }
        Err(e) => fatal(&format!("Transpile error: {}", e)),
    }
}

fn fatal(msg: &str) -> ! {
    eprintln!("syna error: {}", msg);
    process::exit(1);
}
