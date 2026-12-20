# Dokumentasi API dengan OpenAPI

OpenAPI adalah spesifikasi untuk mendeskripsikan HTTP API secara terstruktur. Dokumentasi ini membantu frontend, backend, QA, dan integrator memahami kontrak API.

## Informasi yang perlu didokumentasikan

- Endpoint dan HTTP method.
- Parameter path dan query.
- Request body.
- Response sukses.
- Response error.
- Skema autentikasi.
- Contoh request dan response.

## Contoh konsep spesifikasi

    openapi: 3.0.3
    info:
      title: API Produk
      version: 1.0.0
    paths:
      /health:
        get:
          summary: Memeriksa kesehatan layanan
          responses:
            '200':
              description: Layanan berjalan

Contoh tersebut hanya cuplikan struktur YAML, bukan spesifikasi lengkap.

## Integrasi di Rust

Ekosistem Rust memiliki crate untuk mendeskripsikan skema OpenAPI, misalnya utoipa. Periksa kompatibilitas versi framework dan fitur crate sebelum digunakan.

## Dokumentasi sebagai kontrak

Dokumentasi harus sesuai dengan perilaku server. Jika endpoint berubah, update spesifikasi dan test agar tidak tertinggal.

## Latihan

Dokumentasikan endpoint CRUD produk, termasuk skema request, response, dan error. Pastikan setiap endpoint memiliki contoh penggunaan.
