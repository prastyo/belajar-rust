# Kompresi data dengan Rust

Kompresi mengurangi ukuran data dengan memanfaatkan pola atau redundansi. Pilihan algoritma bergantung pada rasio kompresi, kecepatan, dan kebutuhan streaming.

## Format umum

- gzip: format kompresi yang umum untuk file dan HTTP.
- zlib: format berbasis DEFLATE dengan wrapper tertentu.
- zstd: kompresi modern dengan trade-off kecepatan dan rasio yang baik.
- brotli: sering digunakan untuk konten web.

## Crate

Ekosistem Rust memiliki crate untuk gzip, zlib, zstd, dan brotli. Pilih library yang sesuai dengan format yang harus dibaca atau ditulis.

## Streaming

Untuk file besar, gunakan reader/writer adapter agar data dapat dikompresi atau didekompresi bertahap.

## Decompression bomb

Data terkompresi dapat berkembang menjadi ukuran sangat besar. Batasi ukuran output dan resource ketika memproses file yang tidak tepercaya.

## Latihan

Kompres file teks, ukur ukuran sebelum dan sesudah, lalu dekompresi dan pastikan isi hasil sama dengan sumber.
