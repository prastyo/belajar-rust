# Mengintegrasikan Rust dengan aplikasi lama melalui HTTP

HTTP API adalah salah satu batas integrasi paling sederhana antara aplikasi lama dan layanan Rust.

## Contoh arsitektur

```text
Browser / Client
       |
       v
Aplikasi PHP lama
       |
       | HTTP + JSON
       v
Layanan Rust
       |
       v
Database / sistem lain
```

Aplikasi PHP tetap menangani halaman, autentikasi, atau workflow lama. Layanan Rust menangani satu proses yang dipilih untuk dipisahkan.

## Kontrak API

Contoh request:

```json
{
  "kode_produk": "TAS-01",
  "jumlah": 5
}
```

Contoh response:

```json
{
  "berhasil": true,
  "sisa_stok": 20
}
```

Contoh tersebut hanya ilustrasi kontrak. Implementasi nyata harus menetapkan validasi, autentikasi, status HTTP, dan format error.

## Hal yang wajib diperhatikan

### Timeout

Tetapkan batas waktu request agar aplikasi PHP tidak menunggu tanpa batas.

### Retry

Retry hanya untuk kondisi yang tepat. Operasi perubahan data harus dirancang idempotent atau memiliki mekanisme idempotency key agar retry tidak menggandakan transaksi.

### Autentikasi

Layanan internal tetap membutuhkan autentikasi dan otorisasi. Jangan menganggap jaringan internal otomatis aman.

### Logging

Gunakan correlation ID agar satu request dapat ditelusuri pada log aplikasi PHP dan Rust.

### Rollback

Sediakan cara mengembalikan route ke implementasi lama jika layanan Rust bermasalah.

## Menghindari dual write

Hindari menulis data yang sama ke dua sistem tanpa mekanisme konsistensi yang jelas. Jika migrasi membutuhkan dual write, desain idempotency, rekonsiliasi, dan penanganan kegagalan harus dibuat terlebih dahulu.

## Latihan desain

Pilih satu proses dari aplikasi lama. Buat kontrak endpoint, daftar error, aturan timeout, dan skenario rollback sebelum menulis kode layanan Rust.
