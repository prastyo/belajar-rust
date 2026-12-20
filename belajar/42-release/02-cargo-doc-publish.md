# Dokumentasi dan publikasi crate

## Memeriksa dokumentasi

```bash
cargo doc --no-deps
cargo doc --open
```

Gunakan komentar dokumentasi untuk menjelaskan API publik, parameter, return value, error, dan contoh.

## Memeriksa package

```bash
cargo package
```

Perintah ini memeriksa apakah package dapat dikemas untuk distribusi. Baca peringatan yang dihasilkan, terutama jika file penting tidak ikut masuk.

## Publikasi ke crates.io

Sebelum publish:
1. Pastikan nama crate tersedia.
2. Periksa lisensi.
3. Lengkapi metadata Cargo.toml.
4. Jalankan test dan dokumentasi.
5. Periksa file yang masuk ke package.
6. Pahami bahwa publikasi versi crate bersifat permanen pada crates.io dalam kondisi normal.

Publikasi memerlukan akun dan token crates.io. Jangan menyimpan token ke repository.

## Latihan

Lengkapi metadata package latihan, jalankan cargo package, dan periksa isi package tanpa mempublikasikannya.
