# Konfigurasi CLI dan file config

Aplikasi CLI sering membutuhkan konfigurasi yang dapat disimpan agar pengguna tidak perlu memasukkan argumen berulang kali.

## Sumber konfigurasi

- Command-line argument.
- Environment variable.
- File konfigurasi.
- Nilai default.

## Prioritas

Tentukan urutan prioritas dengan jelas. Pola umum adalah argumen CLI mengalahkan environment variable, lalu file konfigurasi, kemudian default.

## Format file

TOML sering digunakan untuk konfigurasi Rust. Serde dapat membantu deserialisasi ke struct.

## Validasi

Setelah parsing, validasi rentang port, path, timeout, dan field wajib. Parsing sukses belum berarti konfigurasi valid secara bisnis.

## Secret

Jangan menyimpan password dan token di file konfigurasi yang ikut di-commit. Gunakan secret store atau environment aman.

## Latihan

Buat CLI yang membaca konfigurasi dari file TOML dan dapat mengganti port melalui argumen command line.
