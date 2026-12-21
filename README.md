# Syna

**Syna** adalah tool transpiler CLI berbasis **Rust** (tanpa dependency eksternal) yang mengubah kode sumber maupun **satu proyek folder penuh** antar **Lua**, **Python**, **JavaScript**, **Rust**, **Luai**, dan **Fasthon** dengan fungsi yang **100% sama**, sekaligus mempertahankan dan menyesuaikan sintaks **komentar kode** secara otomatis.

## Bahasa yang Didukung Resmi

- **Lua** (`.lua`)
- **Python** (`.py`)
- **JavaScript** (`.js`)
- **Rust** (`.rs`)
- **Luai** (`.luai`) — dialek Bahasa Indonesia berbasis LuaJIT
- **Fasthon** (`.fsn`) — bahasa sintaks bersih dengan blok `end` & interpolasi `${...}`

## Fitur Utama

- **100% Kesetaraan Fungsi**: Logika, kontrol alur (`if`/`elif`/`else`, `while`, `for` naik/turun/step, `for-each`, `break`, `continue`), fungsi, rekursi, array, map/dict, operasi string, dan matematika diterjemahkan secara akurat.
- **Preservasi & Adaptasi Komentar**: Komentar baris, komentar blok multi-baris, komentar inline, komentar berdiri sendiri, dan baris kosong tetap dijaga dan otomatis diubah ke sintaks bahasa target.
- **Validasi Sintaks & Semantik Otomatis (Auto-Reject)**: Syna memeriksa sintaks bahasa sumber (termasuk menggunakan interpreter asli `python3`/`lua`/`node` jika terpasang) dan otomatis **menolak** kode yang memiliki error sintaks atau variabel belum dideklarasikan (seperti `local Nama = Yanto` tanpa tanda kutip).
- **Deteksi Library Eksternal Pintar**: Jika kode memanggil library lain (`requests`, `json`, `fs`, `os`, `time`, `random`, `re`, dll. atau `import`/`require`/`butuh`/`use`), Syna otomatis menambahkan komentar tepat di baris tersebut berisi informasi library yang dipakai, **saran library pengganti** di bahasa target, dan **cara menggantinya**.
- **Konversi Satu Proyek Folder**: Arahkan `syna` ke sebuah folder proyek, maka semua file kode yang didukung otomatis diterjemahkan dengan ekstensi baru, file non-kode (seperti `README.md`, `LICENSE`, `.json`) disalin utuh, dan folder VCS/build (`.git`, `target`, `node_modules`, `__pycache__`) dilewati otomatis.
- **Penyesuaian Otomatis Antar Bahasa**:
  - Indeks **1-based (Lua & Luai)** ↔ **0-based (Python/JS/Rust/Fasthon)** otomatis.
  - `continue` di Lua & Luai diterjemahkan menggunakan `goto` / `lompat_ke` + label.
  - `print` / `cetak` multi-argumen dipisah spasi secara konsisten di semua bahasa.
  - Loop mundur/step negatif di Rust menggunakan `(low..=start).rev()` (aman dari infinite loop saat memakai `continue`).
  - Rust menghasilkan kode aman kompilasi: `.pop().unwrap()`, `.iter().cloned()`, `HashMap::insert()`, `[(expr) as usize]`, `((expr) as f64).sqrt()`, `s.push_str(...)`, parameter `mut`, dan pembagian float.
- **Zero Dependencies**: Dibangun murni dengan Rust `std`.

## Tabel Adaptasi Komentar

| Jenis | Lua / Luai | Python / Fasthon | JavaScript / Rust |
| :--- | :--- | :--- | :--- |
| Baris | `-- teks` | `# teks` | `// teks` |
| Blok | `--[[ teks ]]` | `# baris` (Python) / `/* teks */` (Fasthon) | `/* teks */` |

## Penggunaan CLI

```bash
# Transpile satu file (bahasa sumber otomatis dideteksi dari ekstensi)
syna input.py -t lua -o output.lua
syna program.luai -t rust -o main.rs
syna skrip.fsn -t python -o skrip.py

# Konversi satu proyek folder ke bahasa pilihan
syna ./proyek_saya -t rust -o ./proyek_rust

# Konversi folder tanpa -o (otomatis ke ./proyek_saya_rs)
syna ./proyek_saya -t rust

# Konversi hanya file dari bahasa tertentu dalam folder
syna ./proyek_saya -f py -t js -o ./proyek_js

# Baca dari stdin dan tulis ke stdout
cat skrip.py | syna -f py -t luai

# Periksa sintaks file atau seluruh folder tanpa menulis output
syna input.rs --check
syna ./proyek_saya --check

# Tampilkan daftar bahasa yang didukung resmi
syna languages

# Tampilkan versi
syna --version
```

## Build & Pengujian (GitHub Actions)

Seluruh proses kompilasi, unit test (`cargo test`), uji kompilasi & eksekusi **kode Rust kompleks** (`tests/parity_test.sh` dengan `lua5.4`, `python3`, `node`, dan `rustc`), pengujian konversi folder proyek, serta cross-compile untuk `aarch64-linux-android` dan `x86_64-unknown-linux-gnu` dijalankan otomatis di **GitHub Actions** (`.github/workflows/ci-build.yml`).

## Lisensi

Dirilis di bawah lisensi [Apache License, Version 2.0](LICENSE).
