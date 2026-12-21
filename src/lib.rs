pub mod analysis;
pub mod codegen;
pub mod error;
pub mod ir;
pub mod lang;
pub mod parser;
pub mod project;

pub use error::SynaError;
pub use ir::Program;
pub use lang::Language;
pub use project::{transpile_directory, ProjectReport};

/// Transpile source code from one supported language to another.
pub fn transpile(source: &str, from: Language, to: Language) -> Result<String, SynaError> {
    let mut program = parser::parse(source, from)?;
    analysis::analyze(&mut program);
    Ok(codegen::generate(&program, to))
}

/// Parse and analyze source code without emitting target code.
pub fn check(source: &str, from: Language) -> Result<Program, SynaError> {
    let mut program = parser::parse(source, from)?;
    analysis::analyze(&mut program);
    Ok(program)
}
