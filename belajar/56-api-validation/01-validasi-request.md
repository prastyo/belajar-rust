# Validasi request dan error response API

Validasi request memastikan data dari client sesuai format dan aturan bisnis sebelum diproses.

## Validasi berlapis

1. Validasi sintaks: JSON dapat dibaca dan tipe field sesuai.
2. Validasi format: kode, email, tanggal, dan angka memiliki format benar.
3. Validasi bisnis: stok tidak negatif, kode unik, dan status transisi diperbolehkan.
4. Validasi otorisasi: pengguna boleh melakukan tindakan tersebut.

Validasi format tidak menggantikan validasi bisnis atau otorisasi.

## Bentuk error konsisten

Contoh response:

    {
      "error": {
        "kode": "VALIDATION_ERROR",
        "pesan": "Data request tidak valid",
        "detail": [
          {
            "field": "stok",
            "pesan": "Stok tidak boleh negatif"
          }
        ]
      }
    }

Jangan mengirim stack trace, query SQL, atau detail internal server ke client.

## Status HTTP

- 400 untuk request yang tidak valid.
- 401 jika autentikasi tidak valid atau tidak tersedia.
- 403 jika pengguna tidak memiliki izin.
- 404 jika resource tidak ditemukan.
- 409 untuk konflik seperti kode unik duplikat.
- 422 dapat digunakan untuk kesalahan validasi semantik sesuai kontrak API.
- 500 untuk kegagalan internal yang tidak diharapkan.

Pilih satu kebijakan status dan dokumentasikan agar konsisten.

## Validasi di Rust

Gunakan tipe data untuk membatasi bentuk input, lalu lakukan pemeriksaan tambahan pada field. Untuk validasi kompleks, library seperti validator dapat dipertimbangkan setelah memeriksa dokumentasi dan kebutuhan.

## Latihan

Tambahkan validasi kode produk, nama, dan stok. Buat response error yang konsisten untuk setiap jenis kegagalan.
