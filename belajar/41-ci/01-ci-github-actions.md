# Continuous Integration untuk Rust

Continuous Integration (CI) menjalankan pemeriksaan otomatis ketika kode berubah. CI membantu menemukan error sebelum perubahan digabungkan.

## Pemeriksaan utama

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

- rustfmt memeriksa format kode.
- Clippy memberi saran dan mendeteksi pola yang berpotensi bermasalah.
- cargo test menjalankan test.

## Workflow GitHub Actions

Repository ini memiliki workflow pada `.github/workflows/rust.yml`. Workflow tersebut menjalankan pemeriksaan pada push ke main dan Pull Request menuju main.

## Mengapa CI harus konsisten?

Jika developer menjalankan pemeriksaan berbeda-beda, hasil lokal dan server dapat berbeda. Dokumentasikan versi toolchain dan perintah yang digunakan.

## Menambah target platform

Untuk library lintas platform, pertimbangkan matrix build pada beberapa sistem operasi. Jangan menambahkan banyak target tanpa kebutuhan; setiap target menambah waktu dan biaya CI.

## Latihan

Tambahkan test baru pada proyek contoh, lalu buat perubahan yang sengaja menyebabkan test gagal. Amati hasil workflow dan perbaiki kegagalannya.
