use syna::{transpile, Language};

const ALL_LANGS: [Language; 4] = Language::ALL;

#[test]
fn test_all_16_pairs_basic() {
    let lua_src = "-- greeting\nlocal x = 10 -- init\nprint(x)\n";
    let py_src = "# greeting\nx = 10 # init\nprint(x)\n";
    let js_src = "// greeting\nlet x = 10; // init\nconsole.log(x);\n";
    let rs_src = "fn main() {\n    // greeting\n    let x = 10; // init\n    println!(\"{}\", x);\n}\n";

    let sources = [
        (Language::Lua, lua_src),
        (Language::Python, py_src),
        (Language::JavaScript, js_src),
        (Language::Rust, rs_src),
    ];

    for (from, src) in sources {
        for to in ALL_LANGS {
            let out = transpile(src, from, to)
                .unwrap_or_else(|e| panic!("{} -> {} failed: {}", from, to, e));
            assert!(out.contains("greeting"), "{} -> {} lost leading comment:\n{}", from, to, out);
            assert!(out.contains("init"), "{} -> {} lost inline comment:\n{}", from, to, out);
            match to {
                Language::Lua => assert!(out.contains("-- greeting"), "missing Lua comment:\n{}", out),
                Language::Python => assert!(out.contains("# greeting"), "missing Python comment:\n{}", out),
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
