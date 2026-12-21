# Syna

**Syna** adalah tool transpiler CLI berbasis **Rust** (tanpa dependency eksternal) yang mengubah kode sumber antar **Lua**, **Python**, **JavaScript**, dan **Rust** dengan fungsi yang **100% sama**, sekaligus mempertahankan dan menyesuaikan sintaks **komentar kode** secara otomatis.

## Bahasa yang Didukung Resmi

- **Lua** (`.lua`)
- **Python** (`.py`)
- **JavaScript** (`.js`)
- **Rust** (`.rs`)

## Fitur Utama

- **100% Kesetaraan Fungsi**: Logika, kontrol alur (`if`/`elif`/`else`, `while`, `for` naik/turun/step, `for-each`, `break`, `continue`), fungsi, rekursi, array, map/dict, operasi string, dan matematika diterjemahkan secara akurat.
- **Preservasi & Adaptasi Komentar**: Komentar baris, komentar blok multi-baris, komentar inline, komentar berdiri sendiri, dan baris kosong tetap dijaga dan otomatis diubah ke sintaks bahasa target.
- **Penyesuaian Otomatis Antar Bahasa**:
  - Indeks **1-based (Lua)** ↔ **0-based (Python/JS/Rust)** otomatis (dengan penyederhanaan ekspresi seperti `nums[i]`).
  - `continue` di Lua diterjemahkan menggunakan `goto` + label.
  - `print` multi-argumen dipisah spasi secara konsisten di semua bahasa.
  - Loop mundur/step negatif di Rust menggunakan `(low..=start).rev()` (aman dari infinite loop saat memakai `continue`).
  - Rust menghasilkan kode bersih: `.pop().unwrap()`, `.iter().cloned()`, `HashMap::insert()`, `[(expr) as usize]`, dan literal integer bertipe (`(-7i64).abs()`).
  - Deduplikasi otomatis `tostring()` / `str()` / `String()` saat penggabungan string.
- **Zero Dependencies**: Dibangun murni dengan Rust `std` sehingga binary kecil, cepat, dan deterministik.

## Tabel Adaptasi Komentar

| Jenis | Lua | Python | JavaScript | Rust |
| :--- | :--- | :--- | :--- | :--- |
| Baris | `-- teks` | `# teks` | `// teks` | `// teks` |
| Blok | `--[[ teks ]]` | `# baris` per baris | `/* teks */` | `/* teks */` |

## Penggunaan CLI

```bash
# Transpile file ke bahasa lain (bahasa sumber dideteksi otomatis dari ekstensi)
syna input.py -t lua -o output.lua

# Tentukan bahasa sumber secara eksplisit
syna skrip.txt -f js -t rust -o main.rs

# Baca dari stdin dan tulis ke stdout
cat skrip.py | syna -f py -t js

# Periksa sintaks tanpa menghasilkan kode target
syna input.rs -t py --check

# Tampilkan daftar bahasa yang didukung resmi
syna languages

# Tampilkan versi
syna --version
```

## Arsitektur

1. **Parser** (`src/parser/`): Lexer dan recursive-descent parser khusus untuk Lua, Python, JavaScript, dan Rust yang menghasilkan IR terpadu dengan informasi komentar (`src/ir.rs`).
2. **Analisis** (`src/analysis.rs`): Inferensi tipe, pelacakan mutabilitas variabel, resolusi penggabungan string (`BinOp::Concat`), dan deteksi fungsi `main`.
3. **Codegen** (`src/codegen/`): Generator kode spesifik untuk masing-masing bahasa dengan adaptasi komentar dan idiom yang aman dijalankan/dikompilasi.

## Build & Pengujian (GitHub Actions)

Seluruh proses kompilasi, unit test (`cargo test`), cross-language execution parity test (`tests/parity_test.sh` dengan `lua5.4`, `python3`, `node`, dan `rustc`), serta cross-compile untuk `aarch64-linux-android` dan `x86_64-unknown-linux-gnu` dijalankan otomatis di **GitHub Actions** (`.github/workflows/ci-build.yml`).

## Lisensi

Dirilis di bawah lisensi [Apache License, Version 2.0](LICENSE).
