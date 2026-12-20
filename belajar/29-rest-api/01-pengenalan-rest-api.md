# Pengenalan REST API

REST API memungkinkan aplikasi bertukar data melalui HTTP dengan resource dan method yang jelas.

## Konsep dasar

Contoh resource produk:

| Method | Endpoint | Tujuan |
|---|---|---|
| GET | /products | Mengambil daftar produk |
| GET | /products/{id} | Mengambil satu produk |
| POST | /products | Membuat produk |
| PUT | /products/{id} | Mengganti data produk |
| PATCH | /products/{id} | Mengubah sebagian data |
| DELETE | /products/{id} | Menghapus produk |

Nama endpoint dan bentuk request/response merupakan kontrak API. Dokumentasikan agar client dapat menggunakannya secara konsisten.

## Status HTTP

Beberapa status yang sering digunakan:
- 200 OK: request berhasil.
- 201 Created: resource berhasil dibuat.
- 204 No Content: berhasil tanpa body.
- 400 Bad Request: request tidak valid.
- 401 Unauthorized: autentikasi diperlukan atau gagal.
- 403 Forbidden: akses ditolak.
- 404 Not Found: resource tidak ditemukan.
- 500 Internal Server Error: kesalahan server.

## JSON request dan response

API sering menggunakan JSON. Pastikan field, tipe data, format tanggal, dan aturan validasi dijelaskan secara konsisten.

## Validasi

Jangan langsung mempercayai request client. Validasi input, batasi ukuran payload, periksa otorisasi, dan jangan mengembalikan detail internal database kepada pengguna.

## Latihan desain

Rancang endpoint CRUD untuk master produk. Tentukan method, path, request body, response body, dan status HTTP untuk setiap operasi.
