# Syna

**Syna** is a zero-dependency Rust CLI transpiler that converts source code across **Lua**, **Python**, **JavaScript**, and **Rust** with 100% functional equivalence and full comment preservation/syntax adaptation.

## Supported Languages (Official)

- **Lua** (`.lua`)
- **Python** (`.py`)
- **JavaScript** (`.js`)
- **Rust** (`.rs`)

## Usage

```bash
# Transpile file to another language (source auto-detected from extension)
syna input.py -t lua -o output.lua

# Specify source language explicitly
syna script.txt -f js -t rust -o main.rs

# Read from stdin, write to stdout
cat script.py | syna -f py -t js

# Check syntax and print parsed IR summary
syna input.rs -t py --check

# List officially supported languages
syna languages
```

## Comment Adaptation Rules

| Style | Lua | Python | JavaScript | Rust |
| :--- | :--- | :--- | :--- | :--- |
| Line | `-- text` | `# text` | `// text` | `// text` |
| Block | `--[[ text ]]` | `# line` per line | `/* text */` | `/* text */` |

Leading comments, inline trailing comments, standalone comments, and blank lines are preserved across every conversion pair.

## Architecture

1. **Parser** (`src/parser/`): Dedicated lexers and recursive-descent parsers for Lua, Python, JavaScript, and Rust producing a unified, comment-preserving IR (`src/ir.rs`).
2. **Analysis** (`src/analysis.rs`): Type inference, mutability tracking, string concatenation resolution, and main-function normalization.
3. **Codegen** (`src/codegen/`): Language-specific emitters handling 0-based vs 1-based indexing (Lua), space-separated multi-arg printing, loop range conversion, `goto`-based `continue` in Lua, borrow-checker-clean Rust, and comment syntax adaptation.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
