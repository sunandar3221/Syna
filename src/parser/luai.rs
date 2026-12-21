use crate::error::SynaError;
use crate::ir::*;
use crate::parser::lua;

/// Translate Luai (Indonesian-dialect Lua) source into standard Lua tokens while
/// preserving string literals and comments verbatim, then parse with the Lua parser.
fn luai_to_lua_source(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        // Line comment `-- ...` or block comment `--[[ ... ]]`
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
        // String literal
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
        // Identifier / keyword
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let mapped = match word.as_str() {
                "lokal" => "local",
                "fungsi" => "function",
                "selesai" => "end",
                "jika" => "if",
                "maka" => "then",
                "atau_jika" | "selain_jika" => "elseif",
                "selain_itu" => "else",
                "selama" => "while",
                "lakukan" => "do",
                "untuk" => "for",
                "dalam" => "in",
                "kembalikan" => "return",
                "berhenti" => "break",
                "lompat_ke" => "goto",
                "dan" => "and",
                "atau" => "or",
                "bukan" => "not",
                "benar" => "true",
                "salah" => "false",
                "kosong" | "nihil" => "nil",
                "cetak" => "print",
                "ke_teks" => "tostring",
                "ke_angka" => "tonumber",
                "i_pasangan" => "ipairs",
                "pasangan" => "pairs",
                "tabel" => "table",
                "sisip" => "insert",
                "hapus" => "remove",
                "matematika" => "math",
                "mutlak" => "abs",
                "lantai" => "floor",
                "atap" => "ceil",
                "akar" => "sqrt",
                "minimum" => "min",
                "maksimum" => "max",
                "teks" => "string",
                "huruf_besar" => "upper",
                "huruf_kecil" => "lower",
                "cari" => "find",
                "butuh" | "perlu" => "require",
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

pub fn parse(source: &str) -> Result<Program, SynaError> {
    let lua_src = luai_to_lua_source(source);
    lua::parse(&lua_src)
}
