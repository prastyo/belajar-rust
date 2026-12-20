# Mengintegrasikan Rust dengan Node.js

Rust dapat digunakan sebagai native addon untuk Node.js. Salah satu ekosistem yang dapat dipelajari adalah napi-rs.

## Kapan menggunakan native addon?

- Fungsi CPU-bound menjadi bottleneck.
- Library Rust ingin digunakan dari JavaScript.
- Ada kebutuhan memakai library native yang sudah tersedia di Rust.

Jangan menggunakan native addon hanya untuk mengganti fungsi sederhana yang sudah cepat di JavaScript.

## napi-rs

napi-rs membantu membuat binding berdasarkan Node-API. Periksa dokumentasi versi dan dukungan platform sebelum membuat package.

## Batas integrasi

Perhatikan:
- Konversi tipe JavaScript ke Rust.
- Error Rust menjadi exception atau rejected Promise.
- Biaya copy data.
- Thread safety.
- Packaging binary untuk OS dan arsitektur yang didukung.
- Kompatibilitas versi Node.js.

## Strategi

Mulai dari fungsi murni dengan input-output sederhana. Buat test pembanding agar perilaku JavaScript dan Rust tetap sama.

## Latihan

Buat fungsi Rust untuk menghitung checksum atau agregasi data, ekspor ke Node.js, dan ukur performa pada input realistis.
