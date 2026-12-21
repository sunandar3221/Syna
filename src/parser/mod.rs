pub mod javascript;
pub mod lua;
pub mod python;
pub mod rust_lang;

use crate::error::SynaError;
use crate::ir::Program;
use crate::lang::Language;

pub fn parse(source: &str, lang: Language) -> Result<Program, SynaError> {
    match lang {
        Language::Lua => lua::parse(source),
        Language::Python => python::parse(source),
        Language::JavaScript => javascript::parse(source),
        Language::Rust => rust_lang::parse(source),
    }
}
