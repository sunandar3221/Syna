pub mod fasthon;
pub mod javascript;
pub mod lua;
pub mod luai;
pub mod python;
pub mod rust_lang;

use crate::ir::Program;
use crate::lang::Language;

pub fn generate(program: &Program, target: Language) -> String {
    match target {
        Language::Lua => lua::generate(program),
        Language::Python => python::generate(program),
        Language::JavaScript => javascript::generate(program),
        Language::Rust => rust_lang::generate(program),
        Language::Luai => luai::generate(program),
        Language::Fasthon => fasthon::generate(program),
    }
}

pub(crate) fn escape_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

pub(crate) fn format_float(f: f64) -> String {
    if f.fract() == 0.0 && f.is_finite() {
        format!("{:.1}", f)
    } else {
        format!("{}", f)
    }
}
