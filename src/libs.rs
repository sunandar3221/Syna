use std::collections::HashSet;

use crate::ir::*;
use crate::lang::Language;

pub struct LibAdvice {
    pub library: String,
    pub target_suggestion: &'static str,
    pub how_to_replace: &'static str,
}

pub const KNOWN_EXTERNAL_LIBS: &[&str] = &[
    "json", "cjson", "dkjson", "serde_json",
    "requests", "urllib", "axios", "fetch", "http", "https", "socket", "net", "reqwest",
    "fs", "io", "berkas", "pathlib",
    "os", "sys", "sistem", "process", "path",
    "time", "datetime", "chrono",
    "random", "rand",
    "re", "regex",
    "tkinter", "gui",
    "numpy", "pandas", "sqlite3", "tokio", "serde",
];

pub fn is_known_external_lib(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or(name);
    let base = base.split("::").next().unwrap_or(base);
    KNOWN_EXTERNAL_LIBS.contains(&base)
}

pub fn is_natively_handled_import(module: &str) -> bool {
    matches!(module, "math" | "matematika" | "std::collections::HashMap")
}

pub fn advice_for(module: &str, target: Language) -> LibAdvice {
    let lower = module.to_ascii_lowercase();
    let base = lower.split('.').next().unwrap_or(&lower);
    let base = base.split("::").next().unwrap_or(base);

    let (target_suggestion, how_to_replace) = match base {
        "json" | "cjson" | "dkjson" | "serde_json" => match target {
            Language::Rust => (
                "serde_json",
                "Tambahkan `serde_json` ke Cargo.toml lalu gunakan `serde_json::from_str` / `serde_json::to_string`.",
            ),
            Language::Python => (
                "json (bawaan)",
                "Gunakan `import json` lalu `json.loads()` / `json.dumps()`.",
            ),
            Language::JavaScript => (
                "JSON (bawaan)",
                "Gunakan `JSON.parse()` / `JSON.stringify()` tanpa perlu install paket.",
            ),
            Language::Lua => (
                "dkjson atau cjson",
                "Install via LuaRocks (`luarocks install dkjson`) lalu `local json = require(\"dkjson\")`.",
            ),
            Language::Luai => (
                "dkjson atau cjson",
                "Gunakan `lokal json = butuh(\"dkjson\")` lalu `json.decode` / `json.encode`.",
            ),
            Language::Fasthon => (
                "json (bawaan Fasthon)",
                "Gunakan `json.loads()` / `json.dumps()`.",
            ),
        },
        "requests" | "urllib" | "axios" | "fetch" | "http" | "https" | "socket" | "net" | "reqwest" => match target {
            Language::Rust => (
                "reqwest (atau ureq)",
                "Tambahkan `reqwest = { version = \"0.12\", features = [\"blocking\"] }` ke Cargo.toml lalu gunakan `reqwest::blocking::get(url)`.",
            ),
            Language::Python => (
                "requests (atau urllib bawaan)",
                "Install `pip install requests` lalu gunakan `requests.get(url)`.",
            ),
            Language::JavaScript => (
                "fetch (bawaan Node 18+/browser)",
                "Gunakan `await fetch(url)` atau install `npm install axios`.",
            ),
            Language::Lua => (
                "luasocket / http",
                "Install via LuaRocks (`luarocks install luasocket`) lalu `local http = require(\"socket.http\")`.",
            ),
            Language::Luai => (
                "luasocket / http",
                "Gunakan `lokal http = butuh(\"socket.http\")` lalu `http.request(url)`.",
            ),
            Language::Fasthon => (
                "net (bawaan Fasthon)",
                "Tambahkan `use net` lalu gunakan `net.get(url)`.",
            ),
        },
        "fs" | "io" | "berkas" | "pathlib" => match target {
            Language::Rust => (
                "std::fs (bawaan)",
                "Gunakan `std::fs::read_to_string(path)` / `std::fs::write(path, data)`.",
            ),
            Language::Python => (
                "open() / pathlib (bawaan)",
                "Gunakan `with open(path, 'r') as f:` atau `from pathlib import Path`.",
            ),
            Language::JavaScript => (
                "fs (bawaan Node.js)",
                "Gunakan `const fs = require('fs'); fs.readFileSync(path, 'utf8')`.",
            ),
            Language::Lua => (
                "io (bawaan)",
                "Gunakan `io.open(path, 'r')` lalu `f:read('*a')` dan `f:close()`.",
            ),
            Language::Luai => (
                "berkas (bawaan Luai)",
                "Gunakan `berkas.buka(path, 'r')` lalu `f:baca('*a')` dan `f:tutup()`.",
            ),
            Language::Fasthon => (
                "io (bawaan Fasthon)",
                "Tambahkan `use io` lalu gunakan `io.read(path)` / `io.write(path, data)`.",
            ),
        },
        "os" | "sys" | "sistem" | "process" | "path" => match target {
            Language::Rust => (
                "std::env / std::process (bawaan)",
                "Gunakan `std::env::args()`, `std::env::var()`, atau `std::process::Command`.",
            ),
            Language::Python => (
                "os / sys (bawaan)",
                "Gunakan `import os, sys` lalu `os.environ` / `sys.argv`.",
            ),
            Language::JavaScript => (
                "process / path (bawaan Node.js)",
                "Gunakan `process.env`, `process.argv`, dan `require('path')`.",
            ),
            Language::Lua => (
                "os (bawaan)",
                "Gunakan `os.getenv()`, `os.execute()`, atau `arg`.",
            ),
            Language::Luai => (
                "sistem (bawaan Luai)",
                "Gunakan `sistem.ambil_env()`, `sistem.jalankan()`, atau `arg`.",
            ),
            Language::Fasthon => (
                "os / sys (bawaan Fasthon)",
                "Tambahkan `use os` atau `use sys`.",
            ),
        },
        "time" | "datetime" | "chrono" => match target {
            Language::Rust => (
                "std::time / chrono",
                "Gunakan `std::time::Instant` atau tambahkan crate `chrono` ke Cargo.toml.",
            ),
            Language::Python => (
                "time / datetime (bawaan)",
                "Gunakan `import time` atau `from datetime import datetime`.",
            ),
            Language::JavaScript => (
                "Date (bawaan)",
                "Gunakan `Date.now()` atau `new Date()`.",
            ),
            Language::Lua => (
                "os.time / os.clock (bawaan)",
                "Gunakan `os.time()` atau `os.clock()`.",
            ),
            Language::Luai => (
                "sistem.waktu / sistem.jam (bawaan Luai)",
                "Gunakan `sistem.waktu()` atau `sistem.jam()`.",
            ),
            Language::Fasthon => (
                "time (bawaan Fasthon)",
                "Tambahkan `use time`.",
            ),
        },
        "random" | "rand" => match target {
            Language::Rust => (
                "rand",
                "Tambahkan crate `rand` ke Cargo.toml lalu gunakan `rand::Rng`.",
            ),
            Language::Python => (
                "random (bawaan)",
                "Gunakan `import random` lalu `random.randint(a, b)`.",
            ),
            Language::JavaScript => (
                "Math.random (bawaan)",
                "Gunakan `Math.random()`.",
            ),
            Language::Lua => (
                "math.random (bawaan)",
                "Gunakan `math.randomseed(os.time())` lalu `math.random(a, b)`.",
            ),
            Language::Luai => (
                "matematika.acak (bawaan Luai)",
                "Gunakan `matematika.benih_acak(sistem.waktu())` lalu `matematika.acak(a, b)`.",
            ),
            Language::Fasthon => (
                "math (bawaan Fasthon)",
                "Gunakan fungsi acak pada modul `math`.",
            ),
        },
        "re" | "regex" => match target {
            Language::Rust => (
                "regex",
                "Tambahkan crate `regex` ke Cargo.toml lalu gunakan `regex::Regex::new(...)`.",
            ),
            Language::Python => (
                "re (bawaan)",
                "Gunakan `import re` lalu `re.search()` / `re.findall()`.",
            ),
            Language::JavaScript => (
                "RegExp (bawaan)",
                "Gunakan literal `/pola/` atau `new RegExp(...)`.",
            ),
            Language::Lua => (
                "string.match / string.gsub (bawaan)",
                "Gunakan pola Lua dengan `string.match()` atau `string.gsub()`.",
            ),
            Language::Luai => (
                "teks.cari / teks.ganti (bawaan Luai)",
                "Gunakan `teks.cari()` atau `teks.ganti()`.",
            ),
            Language::Fasthon => (
                "str (bawaan Fasthon)",
                "Gunakan helper string `str.replace` / `str.split`.",
            ),
        },
        _ => match target {
            Language::Rust => (
                "crate eksternal di Cargo.toml",
                "Cari crate padanan di crates.io, tambahkan ke Cargo.toml, lalu sesuaikan pemanggilannya.",
            ),
            Language::Python => (
                "paket PyPI (pip)",
                "Install paket padanan dengan `pip install <nama_paket>` lalu impor ulang.",
            ),
            Language::JavaScript => (
                "paket npm",
                "Install paket padanan dengan `npm install <nama_paket>` lalu impor dengan `require`/`import`.",
            ),
            Language::Lua => (
                "modul LuaRocks",
                "Install modul padanan via LuaRocks atau buat modul lokal lalu `require(...)`.",
            ),
            Language::Luai => (
                "modul .luai / LuaRocks",
                "Buat atau pasang modul padanan lalu muat dengan `butuh(...)`.",
            ),
            Language::Fasthon => (
                "library Fasthon / FFI",
                "Ganti dengan library bawaan Fasthon yang setara atau modul kustom.",
            ),
        },
    };

    LibAdvice {
        library: module.to_string(),
        target_suggestion,
        how_to_replace,
    }
}

pub fn target_import_stmt(module: &str, alias: Option<&str>, target: Language) -> Option<String> {
    let lower = module.to_ascii_lowercase();
    let base = lower.split('.').next().unwrap_or(&lower);
    let base = base.split("::").next().unwrap_or(base);
    let name = alias.unwrap_or(module);

    match base {
        "json" | "cjson" | "dkjson" | "serde_json" => match target {
            Language::Rust => Some("use serde_json;".to_string()),
            Language::Python => Some("import json".to_string()),
            Language::JavaScript => None,
            Language::Lua => Some(format!("local {} = require(\"dkjson\")", name)),
            Language::Luai => Some(format!("lokal {} = butuh(\"dkjson\")", name)),
            Language::Fasthon => Some("use json".to_string()),
        },
        "requests" | "urllib" | "axios" | "fetch" | "http" | "https" | "socket" | "net" | "reqwest" => match target {
            Language::Rust => Some("use reqwest;".to_string()),
            Language::Python => Some("import requests".to_string()),
            Language::JavaScript => None,
            Language::Lua => Some(format!("local {} = require(\"socket.http\")", name)),
            Language::Luai => Some(format!("lokal {} = butuh(\"socket.http\")", name)),
            Language::Fasthon => Some("use net".to_string()),
        },
        "fs" | "io" | "berkas" | "pathlib" => match target {
            Language::Rust => Some("use std::fs;".to_string()),
            Language::Python => Some("from pathlib import Path".to_string()),
            Language::JavaScript => Some(format!("const {} = require(\"fs\");", name)),
            Language::Lua | Language::Luai => None,
            Language::Fasthon => Some("use io".to_string()),
        },
        "os" | "sys" | "sistem" | "process" | "path" => match target {
            Language::Rust => Some("use std::env;".to_string()),
            Language::Python => Some("import os".to_string()),
            Language::JavaScript => Some(format!("const {} = require(\"os\");", name)),
            Language::Lua | Language::Luai => None,
            Language::Fasthon => Some("use os".to_string()),
        },
        "time" | "datetime" | "chrono" => match target {
            Language::Rust => Some("use std::time;".to_string()),
            Language::Python => Some("import time".to_string()),
            Language::JavaScript | Language::Lua | Language::Luai => None,
            Language::Fasthon => Some("use time".to_string()),
        },
        "random" | "rand" => match target {
            Language::Rust => Some("use rand;".to_string()),
            Language::Python => Some("import random".to_string()),
            Language::JavaScript | Language::Lua | Language::Luai => None,
            Language::Fasthon => Some("use math".to_string()),
        },
        "re" | "regex" => match target {
            Language::Rust => Some("use regex;".to_string()),
            Language::Python => Some("import re".to_string()),
            Language::JavaScript | Language::Lua | Language::Luai | Language::Fasthon => None,
        },
        _ => match target {
            Language::Rust => Some(format!("use {};", module.replace('.', "::"))),
            Language::Python => Some(format!("import {}", module)),
            Language::JavaScript => Some(format!("const {} = require(\"{}\");", name, module)),
            Language::Lua => Some(format!("local {} = require(\"{}\")", name, module)),
            Language::Luai => Some(format!("lokal {} = butuh(\"{}\")", name, module)),
            Language::Fasthon => Some(format!("use {}", module)),
        },
    }
}

pub fn format_import_emission(module: &str, alias: Option<&str>, target: Language) -> (Option<String>, String) {
    let advice = advice_for(module, target);
    let stmt = target_import_stmt(module, alias, target);
    let comment = format!(
        " [Syna Library] '{}' diganti dengan '{}' di {} ({})",
        advice.library,
        advice.target_suggestion,
        target.display_name(),
        advice.how_to_replace
    );
    (stmt, comment)
}

pub fn format_import_comments(module: &str, alias: Option<&str>, target: Language) -> Vec<String> {
    let advice = advice_for(module, target);
    let alias_note = match alias {
        Some(a) if a != module => format!(" (alias: {})", a),
        _ => String::new(),
    };
    vec![
        format!(
            " [Syna Library] Baris ini memakai library eksternal '{}'{}",
            advice.library, alias_note
        ),
        format!(
            " [Syna Saran {}] Gunakan '{}' | Cara ganti: {}",
            target.display_name(),
            advice.target_suggestion,
            advice.how_to_replace
        ),
    ]
}

pub fn format_usage_comment(module: &str, target: Language) -> String {
    let advice = advice_for(module, target);
    format!(
        " [Syna Library] Memakai '{}' -> Saran di {}: '{}' ({})",
        advice.library,
        target.display_name(),
        advice.target_suggestion,
        advice.how_to_replace
    )
}

/// Inspect ONLY the expressions directly belonging to `stmt` (not nested block bodies)
/// and return any external library module names referenced on this line.
pub fn collect_stmt_external_libs(stmt: &Stmt, imported: &HashSet<String>) -> Vec<String> {
    let mut found = Vec::new();
    match stmt {
        Stmt::VarDecl { value, .. } => collect_expr_libs(value, imported, &mut found),
        Stmt::Assign { target, value, .. } => {
            match target {
                AssignTarget::Index(obj, idx) => {
                    collect_expr_libs(obj, imported, &mut found);
                    collect_expr_libs(idx, imported, &mut found);
                }
                AssignTarget::Field(obj, _) => collect_expr_libs(obj, imported, &mut found),
                AssignTarget::Ident(_) => {}
            }
            collect_expr_libs(value, imported, &mut found);
        }
        Stmt::ExprStmt(e) | Stmt::Return(Some(e)) => collect_expr_libs(e, imported, &mut found),
        Stmt::If { cond, .. } | Stmt::While { cond, .. } => {
            collect_expr_libs(cond, imported, &mut found)
        }
        Stmt::ForRange { start, end, step, .. } => {
            collect_expr_libs(start, imported, &mut found);
            collect_expr_libs(end, imported, &mut found);
            if let Some(st) = step {
                collect_expr_libs(st, imported, &mut found);
            }
        }
        Stmt::ForEach { iter, .. } => collect_expr_libs(iter, imported, &mut found),
        _ => {}
    }
    found
}

fn collect_expr_libs(expr: &Expr, imported: &HashSet<String>, found: &mut Vec<String>) {
    match expr {
        Expr::Field { object, .. } => {
            if let Expr::Ident(name) = object.as_ref() {
                if (imported.contains(name) || is_known_external_lib(name))
                    && !is_natively_handled_import(name)
                    && !found.contains(name)
                {
                    found.push(name.clone());
                }
            } else {
                collect_expr_libs(object, imported, found);
            }
        }
        Expr::MethodCall { object, args, .. } => {
            if let Expr::Ident(name) = object.as_ref() {
                if (imported.contains(name) || is_known_external_lib(name))
                    && !is_natively_handled_import(name)
                    && !found.contains(name)
                {
                    found.push(name.clone());
                }
            } else {
                collect_expr_libs(object, imported, found);
            }
            for a in args {
                collect_expr_libs(a, imported, found);
            }
        }
        Expr::Call { args, .. } | Expr::BuiltinCall { args, .. } => {
            for a in args {
                collect_expr_libs(a, imported, found);
            }
        }
        Expr::Binary { left, right, .. } => {
            collect_expr_libs(left, imported, found);
            collect_expr_libs(right, imported, found);
        }
        Expr::Unary { expr: inner, .. } | Expr::Grouped(inner) => {
            collect_expr_libs(inner, imported, found);
        }
        Expr::ArrayLit(items) => {
            for i in items {
                collect_expr_libs(i, imported, found);
            }
        }
        Expr::MapLit(pairs) => {
            for (k, v) in pairs {
                collect_expr_libs(k, imported, found);
                collect_expr_libs(v, imported, found);
            }
        }
        Expr::Index { object, index } => {
            collect_expr_libs(object, imported, found);
            collect_expr_libs(index, imported, found);
        }
        _ => {}
    }
}
