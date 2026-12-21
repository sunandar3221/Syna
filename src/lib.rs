pub mod analysis;
pub mod codegen;
pub mod error;
pub mod ir;
pub mod lang;
pub mod libs;
pub mod parser;
pub mod project;
pub mod validate;

pub use error::SynaError;
pub use ir::Program;
pub use lang::Language;
pub use project::{transpile_directory, ProjectReport};

#[derive(Debug, Clone)]
pub struct TranspileOptions {
    pub native_check: bool,
    pub allow_undefined: bool,
}

impl Default for TranspileOptions {
    fn default() -> Self {
        Self {
            native_check: true,
            allow_undefined: false,
        }
    }
}

/// Transpile source code with strict validation enabled (rejects undefined variables).
pub fn transpile(source: &str, from: Language, to: Language) -> Result<String, SynaError> {
    let opts = TranspileOptions {
        native_check: false,
        allow_undefined: false,
    };
    let (out, _warnings) = transpile_with_options(source, from, to, &opts)?;
    Ok(out)
}

/// Transpile source code and return any non-fatal analysis warnings.
pub fn transpile_with_warnings(
    source: &str,
    from: Language,
    to: Language,
) -> Result<(String, Vec<String>), SynaError> {
    let opts = TranspileOptions {
        native_check: false,
        allow_undefined: false,
    };
    transpile_with_options(source, from, to, &opts)
}

/// Transpile source code using explicit validation options.
pub fn transpile_with_options(
    source: &str,
    from: Language,
    to: Language,
    opts: &TranspileOptions,
) -> Result<(String, Vec<String>), SynaError> {
    if opts.native_check {
        validate::native_syntax_check(source, from)?;
    }
    let mut program = parser::parse(source, from)?;
    analysis::analyze(&mut program);
    if !opts.allow_undefined && !program.warnings.is_empty() {
        return Err(SynaError::new(format!(
            "Source validation failed (rejected):\n  - {}",
            program.warnings.join("\n  - ")
        )));
    }
    let out = codegen::generate(&program, to);
    Ok((out, program.warnings))
}

/// Parse and analyze source code without emitting target code.
pub fn check(source: &str, from: Language) -> Result<Program, SynaError> {
    let mut program = parser::parse(source, from)?;
    analysis::analyze(&mut program);
    Ok(program)
}
