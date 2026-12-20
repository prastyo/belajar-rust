# Mengakses database dari Rust

Aplikasi backend sering perlu membaca dan mengubah data relasional. Sebelum memilih crate, pahami kebutuhan database, driver, koneksi, transaksi, dan model error.

## Konsep dasar

- Connection: koneksi aplikasi ke database.
- Query: perintah untuk membaca atau mengubah data.
- Parameter binding: mengirim nilai sebagai parameter, bukan menggabungkan input ke string SQL.
- Transaction: sekumpulan operasi yang dijalankan sebagai satu unit.
- Pool: kumpulan koneksi yang dapat digunakan ulang.

## Hindari SQL injection

Jangan membuat query dengan menggabungkan input pengguna:

```rust
// Hindari pola ini:
let sql = format!("SELECT * FROM produk WHERE kode = '{}'", kode);
```

Gunakan parameter binding yang disediakan driver atau library database.

## Pilih library sesuai database

Setiap database memiliki dukungan driver yang berbeda. Periksa:
- Database server yang digunakan.
- Versi server dan protokol.
- Dukungan TLS dan autentikasi.
- Dukungan transaksi dan tipe data.
- Kesesuaian versi crate dengan toolchain.

Jangan menganggap semua crate mendukung semua database. Periksa dokumentasi resmi sebelum memilih dependency.

## Mengapa latihan menggunakan SQLite?

SQLite cocok untuk latihan lokal karena database dapat disimpan sebagai file dan tidak memerlukan server terpisah. Konsep query dan transaksi tetap dapat dipelajari.

## Latihan

Rancang tabel produk dengan kode sebagai key, nama, harga, dan stok. Tentukan query untuk tambah, baca, ubah, dan hapus data.
