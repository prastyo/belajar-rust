# Proyek 8: Log parser

CLI sederhana untuk menghitung jumlah baris INFO, WARN, dan ERROR dari file log.

## Menjalankan

    cargo run -- aplikasi.log

Contoh isi file:

    INFO aplikasi dimulai
    WARN koneksi lambat
    ERROR gagal membaca data

## Test

    cargo test

## Latihan pengembangan

- Tambahkan filter rentang tanggal.
- Hitung error per kategori.
- Ekspor ringkasan ke JSON.
- Proses file besar secara streaming.
- Tambahkan test untuk baris tanpa level.
