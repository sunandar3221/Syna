use syna::{transpile, Language};

const ALL_LANGS: [Language; 6] = Language::ALL;

#[test]
fn test_all_36_pairs_basic() {
    let lua_src = "-- greeting\nlocal x = 10 -- init\nprint(x)\n";
    let py_src = "# greeting\nx = 10 # init\nprint(x)\n";
    let js_src = "// greeting\nlet x = 10; // init\nconsole.log(x);\n";
    let rs_src = "fn main() {\n    // greeting\n    let x = 10; // init\n    println!(\"{}\", x);\n}\n";
    let luai_src = "-- greeting\nlokal x = 10 -- init\ncetak(x)\n";
    let fsn_src = "# greeting\nvar x = 10 # init\nprint(x)\n";

    let sources = [
        (Language::Lua, lua_src),
        (Language::Python, py_src),
        (Language::JavaScript, js_src),
        (Language::Rust, rs_src),
        (Language::Luai, luai_src),
        (Language::Fasthon, fsn_src),
    ];

    for (from, src) in sources {
        for to in ALL_LANGS {
            let out = transpile(src, from, to)
                .unwrap_or_else(|e| panic!("{} -> {} failed: {}", from, to, e));
            assert!(out.contains("greeting"), "{} -> {} lost leading comment:\n{}", from, to, out);
            assert!(out.contains("init"), "{} -> {} lost inline comment:\n{}", from, to, out);
            match to {
                Language::Lua | Language::Luai => {
                    assert!(out.contains("-- greeting"), "missing Lua/Luai comment:\n{}", out)
                }
                Language::Python | Language::Fasthon => {
                    assert!(out.contains("# greeting"), "missing Python/Fasthon comment:\n{}", out)
                }
                Language::JavaScript | Language::Rust => {
                    assert!(out.contains("// greeting"), "missing C-style comment:\n{}", out)
                }
            }
        }
    }
}

#[test]
fn test_block_comment_adaptation() {
    let js_src = "/* multi\nline */\nlet a = 1;\n";
    let py_out = transpile(js_src, Language::JavaScript, Language::Python).unwrap();
    assert!(py_out.contains("# multi"), "py:\n{}", py_out);
    assert!(py_out.contains("#line"), "py:\n{}", py_out);

    let lua_out = transpile(js_src, Language::JavaScript, Language::Lua).unwrap();
    assert!(lua_out.contains("--[[ multi"), "lua:\n{}", lua_out);
    assert!(lua_out.contains("]]"), "lua:\n{}", lua_out);

    let rs_out = transpile(js_src, Language::JavaScript, Language::Rust).unwrap();
    assert!(rs_out.contains("/* multi"), "rs:\n{}", rs_out);
}

#[test]
fn test_lua_one_based_index_conversion() {
    let lua_src = "local arr = {10, 20, 30}\nprint(arr[1])\nprint(arr[3])\n";
    let py_out = transpile(lua_src, Language::Lua, Language::Python).unwrap();
    assert!(py_out.contains("arr[0]"), "expected arr[0]:\n{}", py_out);
    assert!(py_out.contains("arr[2]"), "expected arr[2]:\n{}", py_out);

    let js_out = transpile(lua_src, Language::Lua, Language::JavaScript).unwrap();
    assert!(js_out.contains("arr[0]"), "expected arr[0]:\n{}", js_out);
    assert!(js_out.contains("arr[2]"), "expected arr[2]:\n{}", js_out);

    let back_lua = transpile(&py_out, Language::Python, Language::Lua).unwrap();
    assert!(back_lua.contains("arr[1]"), "expected arr[1]:\n{}", back_lua);
    assert!(back_lua.contains("arr[3]"), "expected arr[3]:\n{}", back_lua);
}

#[test]
fn test_functions_recursion_and_loops() {
    let py_src = "\
# Compute factorial recursively
def fact(n):
    if n <= 1:
        return 1
    return n * fact(n - 1)

total = 0
for i in range(1, 6):
    total += fact(i)
print(total)
";
    for to in ALL_LANGS {
        let out = transpile(py_src, Language::Python, to).unwrap();
        assert!(out.contains("Compute factorial recursively"), "{} lost comment:\n{}", to, out);
        assert!(out.contains("fact"), "{} lost function:\n{}", to, out);
    }
}

#[test]
fn test_syntax_error_reported() {
    let bad = "if (x == 1 {\n";
    let err = transpile(bad, Language::JavaScript, Language::Python);
    assert!(err.is_err());
}

#[test]
fn test_python_dedented_comments_and_main_guard() {
    let py_src = "\
def a():
    return 1

# comment between functions
def b():
    return 2

if __name__ == \"__main__\":
    print(a() + b())
";
    let rs_out = transpile(py_src, Language::Python, Language::Rust).unwrap();
    let comment_pos = rs_out.find("// comment between functions").unwrap();
    let fn_b_pos = rs_out.find("fn b()").unwrap();
    let return_pos = rs_out.find("return 1;").unwrap();
    assert!(
        return_pos < comment_pos && comment_pos < fn_b_pos,
        "comment should be outside fn a:\n{}",
        rs_out
    );
    assert!(!rs_out.contains("__name__"), "__name__ guard should be unwrapped:\n{}", rs_out);
}

#[test]
fn test_rust_codegen_hardening() {
    let py_src = "\
items = [1, 2, 3]
last = items.pop()
for x in items:
    print(x)
for k in range(5, 0, -1):
    print(k)
print(abs(-7), min(3, 9), max(3, 9))
";
    let rs_out = transpile(py_src, Language::Python, Language::Rust).unwrap();
    assert!(rs_out.contains(".pop().unwrap()"), "expected .pop().unwrap():\n{}", rs_out);
    assert!(rs_out.contains(".iter().cloned()"), "expected .iter().cloned():\n{}", rs_out);
    assert!(rs_out.contains("(1..=5).rev()"), "expected (1..=5).rev():\n{}", rs_out);
    assert!(rs_out.contains("(-7i64).abs()"), "expected (-7i64).abs():\n{}", rs_out);
    assert!(rs_out.contains("(3i64).min(9)"), "expected (3i64).min(9):\n{}", rs_out);
}

#[test]
fn test_lua_index_folding_and_contains() {
    let lua_src = "\
local nums = {10, 20, 30}
for i = 1, #nums do
    print(nums[i])
end
print(nums[#nums])
";
    let out = transpile(lua_src, Language::Lua, Language::Lua).unwrap();
    assert!(out.contains("nums[i]"), "expected folded nums[i]:\n{}", out);
    assert!(out.contains("nums[#nums]"), "expected folded nums[#nums]:\n{}", out);
    assert!(!out.contains("- 1 + 1"), "should not contain - 1 + 1:\n{}", out);
}

#[test]
fn test_hashmap_codegen_and_roundtrip() {
    let py_src = "\
scores = {\"alice\": 10}
scores[\"bob\"] = 20
print(scores[\"alice\"])
";
    let rs_out = transpile(py_src, Language::Python, Language::Rust).unwrap();
    assert!(rs_out.contains("scores.insert("), "expected HashMap::insert:\n{}", rs_out);
    assert!(!rs_out.contains("as usize"), "string key should not cast as usize:\n{}", rs_out);
}

#[test]
fn test_luai_keywords_and_stdlib() {
    let luai_src = "\
-- Fungsi sederhana Luai
lokal fungsi tambah(a, b)
    kembalikan a + b
selesai

lokal daftar = {1, 2, 3}
tabel.sisip(daftar, 4)
cetak(tambah(daftar[1], matematika.mutlak(-5)))
";
    let py_out = transpile(luai_src, Language::Luai, Language::Python).unwrap();
    assert!(py_out.contains("def tambah(a, b):"), "py:\n{}", py_out);
    assert!(py_out.contains("daftar.append(4)"), "py:\n{}", py_out);
    assert!(py_out.contains("abs(-5)"), "py:\n{}", py_out);

    let back_luai = transpile(&py_out, Language::Python, Language::Luai).unwrap();
    assert!(back_luai.contains("fungsi tambah"), "luai:\n{}", back_luai);
    assert!(back_luai.contains("kembalikan"), "luai:\n{}", back_luai);
    assert!(back_luai.contains("tabel.sisip"), "luai:\n{}", back_luai);
    assert!(back_luai.contains("matematika.mutlak"), "luai:\n{}", back_luai);
}

#[test]
fn test_fasthon_syntax_and_interpolation() {
    let fsn_src = "\
# Program Fasthon
nama = \"Syna\"
print \"Halo ${nama}\"
fn kali(a, b)
    return a * b
end
hasil = 0
for i = 1 to 4 do
    hasil += kali(i, 2)
end
print(hasil)
";
    let py_out = transpile(fsn_src, Language::Fasthon, Language::Python).unwrap();
    assert!(py_out.contains("def kali(a, b):"), "py:\n{}", py_out);
    assert!(py_out.contains("for i in range(1, 5):"), "py:\n{}", py_out);
    assert!(py_out.contains("Halo "), "py:\n{}", py_out);

    let back_fsn = transpile(&py_out, Language::Python, Language::Fasthon).unwrap();
    assert!(back_fsn.contains("fn kali(a, b)"), "fsn:\n{}", back_fsn);
    assert!(back_fsn.contains("end"), "fsn:\n{}", back_fsn);
}

#[test]
fn test_project_folder_conversion() {
    let base = std::env::temp_dir().join("syna_proj_test");
    let in_dir = base.join("in");
    let out_dir = base.join("out");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(in_dir.join("sub")).unwrap();

    std::fs::write(in_dir.join("main.py"), "# main\nprint(1 + 2)\n").unwrap();
    std::fs::write(in_dir.join("sub/helper.luai"), "-- helper\ncetak(5)\n").unwrap();
    std::fs::write(in_dir.join("README.md"), "# Demo\n").unwrap();

    let report = syna::transpile_directory(&in_dir, &out_dir, None, Language::Rust, false).unwrap();
    assert_eq!(report.converted, 2);
    assert_eq!(report.copied, 1);
    assert!(out_dir.join("main.rs").exists());
    assert!(out_dir.join("sub/helper.rs").exists());
    assert!(out_dir.join("README.md").exists());

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn test_rejects_undefined_variable() {
    let lua_src = "local Nama = Yanto\nprint(\"Halo \" .. Nama)\n";
    let err = syna::transpile(lua_src, Language::Lua, Language::Rust);
    assert!(err.is_err(), "expected Syna to reject undefined variable 'Yanto'");
    let msg = err.unwrap_err().to_string();
    assert!(msg.contains("Yanto"), "error should mention 'Yanto', got: {}", msg);
}

#[test]
fn test_external_library_detection_and_advice() {
    let py_src = "\
import requests
import json
resp = requests.get(\"https://example.com\")
data = json.loads(\"{\\\"a\\\": 1}\")
";
    let rs_out = transpile(py_src, Language::Python, Language::Rust).unwrap();
    assert!(rs_out.contains("[Syna Library]"), "rs:\n{}", rs_out);
    assert!(rs_out.contains("reqwest"), "expected reqwest suggestion:\n{}", rs_out);
    assert!(rs_out.contains("serde_json"), "expected serde_json suggestion:\n{}", rs_out);

    let js_out = transpile(py_src, Language::Python, Language::JavaScript).unwrap();
    assert!(js_out.contains("fetch"), "expected fetch suggestion:\n{}", js_out);
    assert!(js_out.contains("JSON"), "expected JSON suggestion:\n{}", js_out);

    let lua_out = transpile(py_src, Language::Python, Language::Lua).unwrap();
    assert!(lua_out.contains("-- [Syna Library]"), "expected Lua comment:\n{}", lua_out);
    assert!(lua_out.contains("luasocket"), "expected luasocket suggestion:\n{}", lua_out);

    let luai_out = transpile(py_src, Language::Python, Language::Luai).unwrap();
    assert!(luai_out.contains("di Luai"), "expected Luai-specific advice:\n{}", luai_out);
    assert!(luai_out.contains("lokal json = butuh(\"dkjson\")"), "expected Luai import:\n{}", luai_out);

    let fsn_out = transpile(py_src, Language::Python, Language::Fasthon).unwrap();
    assert!(fsn_out.contains("# [Syna Library]"), "expected Fasthon comment:\n{}", fsn_out);
    assert!(rs_out.contains("use reqwest;"), "expected Rust reqwest import:\n{}", rs_out);
    assert!(rs_out.contains("use serde_json;"), "expected Rust serde_json import:\n{}", rs_out);
    assert!(lua_out.contains("local json = require(\"dkjson\")"), "expected Lua dkjson import:\n{}", lua_out);
}

#[test]
fn test_fasthon_dollar_var_and_implicit_return() {
    let fsn_src = "\
Nama = \"Sugi\"
print(\"Halo dunia, nama saya $Nama\")
fn tambah a b
    a + b
end
print(tambah(10, 20))
";
    let rs_out = transpile(fsn_src, Language::Fasthon, Language::Rust).unwrap();
    assert!(rs_out.contains("let Nama = String::from(\"Sugi\");"), "rs:\n{}", rs_out);
    assert!(rs_out.contains("format!"), "expected interpolated format!:\n{}", rs_out);
    assert!(rs_out.contains("return a + b;"), "expected implicit return:\n{}", rs_out);

    let py_out = transpile(fsn_src, Language::Fasthon, Language::Python).unwrap();
    assert!(py_out.contains("str(Nama)"), "py:\n{}", py_out);
    assert!(py_out.contains("return a + b"), "py implicit return:\n{}", py_out);
}

#[test]
fn test_rust_stability_edge_cases() {
    let py_src = "\
arr = []
arr.append(1)
m = {}
m[\"k\"] = 2
x = 1 + 2.5
s = \"Halo\"
print(s[0])
print(arr)
";
    let rs_out = transpile(py_src, Language::Python, Language::Rust).unwrap();
    assert!(rs_out.contains("#![allow("), "expected allow header:\n{}", rs_out);
    assert!(rs_out.contains("Vec::<i64>::new()"), "expected typed empty vec:\n{}", rs_out);
    assert!(rs_out.contains("HashMap::<String, i64>::new()"), "expected typed empty map:\n{}", rs_out);
    assert!(rs_out.contains("(1) as f64"), "expected mixed int/float cast:\n{}", rs_out);
    assert!(rs_out.contains(".chars().nth("), "expected string char indexing:\n{}", rs_out);
    assert!(rs_out.contains("{:?}"), "expected Debug format for array print:\n{}", rs_out);

    // Round-trip generated Rust back through Syna parser (#![allow(...)] skipped cleanly)
    let back_py = transpile(&rs_out, Language::Rust, Language::Python);
    assert!(back_py.is_ok(), "round-trip failed: {:?}", back_py.err());
}
