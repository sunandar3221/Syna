use crate::codegen::lua;
use crate::ir::Program;

/// Generate standard Lua first, then map Lua keywords and stdlib modules to
/// official Luai Indonesian syntax while keeping string literals and comments intact.
fn lua_to_luai_source(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len() + 32);
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        // Comments preserved verbatim
        if ch == '-' && chars.get(i + 1) == Some(&'-') {
            out.push('-');
            out.push('-');
            i += 2;
            if chars.get(i) == Some(&'[') && chars.get(i + 1) == Some(&'[') {
                out.push('[');
                out.push('[');
                i += 2;
                while i < chars.len() {
                    out.push(chars[i]);
                    if chars[i] == ']' && chars.get(i + 1) == Some(&']') {
                        out.push(']');
                        i += 2;
                        break;
                    }
                    i += 1;
                }
            } else {
                while i < chars.len() {
                    out.push(chars[i]);
                    if chars[i] == '\n' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
            }
            continue;
        }
        // String literals preserved verbatim
        if ch == '"' || ch == '\'' {
            let quote = ch;
            out.push(ch);
            i += 1;
            while i < chars.len() {
                let c = chars[i];
                out.push(c);
                i += 1;
                if c == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                } else if c == quote {
                    break;
                }
            }
            continue;
        }
        // Identifiers / keywords
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let mapped = match word.as_str() {
                "local" => "lokal",
                "function" => "fungsi",
                "end" => "selesai",
                "if" => "jika",
                "then" => "maka",
                "elseif" => "atau_jika",
                "else" => "selain_itu",
                "while" => "selama",
                "do" => "lakukan",
                "for" => "untuk",
                "in" => "dalam",
                "return" => "kembalikan",
                "break" => "berhenti",
                "goto" => "lompat_ke",
                "and" => "dan",
                "or" => "atau",
                "not" => "bukan",
                "true" => "benar",
                "false" => "salah",
                "nil" => "nihil",
                "print" => "cetak",
                "tostring" => "ke_teks",
                "tonumber" => "ke_angka",
                "ipairs" => "i_pasangan",
                "pairs" => "pasangan",
                "table" => "tabel",
                "insert" => "sisip",
                "remove" => "hapus",
                "math" => "matematika",
                "abs" => "mutlak",
                "floor" => "lantai",
                "ceil" => "atap",
                "sqrt" => "akar",
                "min" => "minimum",
                "max" => "maksimum",
                "string" => "teks",
                "upper" => "huruf_besar",
                "lower" => "huruf_kecil",
                "find" => "cari",
                other => other,
            };
            out.push_str(mapped);
            continue;
        }
        out.push(ch);
        i += 1;
    }

    out
}

pub fn generate(program: &Program) -> String {
    let lua_out = lua::generate_for(program, crate::lang::Language::Luai);
    lua_to_luai_source(&lua_out)
}
