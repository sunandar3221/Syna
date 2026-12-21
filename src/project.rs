use std::fs;
use std::path::{Path, PathBuf};

use crate::error::SynaError;
use crate::lang::Language;
use crate::{check, transpile};

const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "__pycache__",
    ".venv",
    ".idea",
    ".vscode",
    ".download",
];

#[derive(Debug, Clone)]
pub struct ProjectReport {
    pub converted: usize,
    pub copied: usize,
    pub skipped: usize,
    pub output_dir: PathBuf,
}

/// Recursively convert an entire project directory to `target` language.
/// - Supported source files are transpiled and written with the target extension.
/// - Non-source assets (README, LICENSE, JSON, etc.) are copied as-is.
/// - Build/VCS directories (`.git`, `target`, `node_modules`, etc.) are skipped.
pub fn transpile_directory(
    input_dir: &Path,
    output_dir: &Path,
    filter_from: Option<Language>,
    target: Language,
    check_only: bool,
) -> Result<ProjectReport, SynaError> {
    if !input_dir.is_dir() {
        return Err(SynaError::new(format!(
            "Input path '{}' is not a directory",
            input_dir.display()
        )));
    }

    if !check_only {
        let abs_in = fs::canonicalize(input_dir).unwrap_or_else(|_| input_dir.to_path_buf());
        if output_dir.exists() {
            let abs_out = fs::canonicalize(output_dir).unwrap_or_else(|_| output_dir.to_path_buf());
            if abs_out == abs_in || abs_out.starts_with(&abs_in) {
                return Err(SynaError::new(
                    "Output directory cannot be the same as or inside the input directory",
                ));
            }
        } else if output_dir.starts_with(input_dir) {
            return Err(SynaError::new(
                "Output directory cannot be inside the input directory",
            ));
        }
        fs::create_dir_all(output_dir).map_err(|e| {
            SynaError::new(format!(
                "Failed to create output directory '{}': {}",
                output_dir.display(),
                e
            ))
        })?;
    }

    let mut report = ProjectReport {
        converted: 0,
        copied: 0,
        skipped: 0,
        output_dir: output_dir.to_path_buf(),
    };

    visit_dir(
        input_dir,
        input_dir,
        output_dir,
        filter_from,
        target,
        check_only,
        &mut report,
    )?;

    Ok(report)
}

fn visit_dir(
    root_in: &Path,
    current: &Path,
    root_out: &Path,
    filter_from: Option<Language>,
    target: Language,
    check_only: bool,
    report: &mut ProjectReport,
) -> Result<(), SynaError> {
    let entries = fs::read_dir(current).map_err(|e| {
        SynaError::new(format!(
            "Failed to read directory '{}': {}",
            current.display(),
            e
        ))
    })?;

    for entry in entries {
        let entry = entry.map_err(|e| SynaError::new(format!("Directory entry error: {}", e)))?;
        let path = entry.path();
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();

        if path.is_dir() {
            if SKIP_DIRS.contains(&name_str.as_ref()) {
                report.skipped += 1;
                continue;
            }
            visit_dir(root_in, &path, root_out, filter_from, target, check_only, report)?;
            continue;
        }

        let rel = path.strip_prefix(root_in).unwrap_or(&path);
        let detected = Language::from_path(&path);
        let should_convert = match (detected, filter_from) {
            (Some(src), None) => Some(src),
            (Some(src), Some(f)) if src == f => Some(src),
            _ => None,
        };

        if let Some(src_lang) = should_convert {
            let source = fs::read_to_string(&path).map_err(|e| {
                SynaError::new(format!("Failed to read '{}': {}", rel.display(), e))
            })?;
            if check_only {
                check(&source, src_lang).map_err(|e| {
                    SynaError::new(format!("In '{}': {}", rel.display(), e))
                })?;
                report.converted += 1;
            } else {
                let transpiled = transpile(&source, src_lang, target).map_err(|e| {
                    SynaError::new(format!("In '{}': {}", rel.display(), e))
                })?;
                let mut dest = root_out.join(rel);
                dest.set_extension(target.extension());
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent).map_err(|e| {
                        SynaError::new(format!(
                            "Failed to create directory '{}': {}",
                            parent.display(),
                            e
                        ))
                    })?;
                }
                fs::write(&dest, transpiled).map_err(|e| {
                    SynaError::new(format!("Failed to write '{}': {}", dest.display(), e))
                })?;
                report.converted += 1;
            }
        } else if !check_only {
            let dest = root_out.join(rel);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    SynaError::new(format!(
                        "Failed to create directory '{}': {}",
                        parent.display(),
                        e
                    ))
                })?;
            }
            fs::copy(&path, &dest).map_err(|e| {
                SynaError::new(format!(
                    "Failed to copy '{}' -> '{}': {}",
                    rel.display(),
                    dest.display(),
                    e
                ))
            })?;
            report.copied += 1;
        }
    }

    Ok(())
}
