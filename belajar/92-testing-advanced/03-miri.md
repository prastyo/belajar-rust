# Miri untuk memeriksa perilaku unsafe

Miri adalah interpreter untuk subset Rust MIR yang dapat membantu mendeteksi sejumlah perilaku tidak terdefinisi dan pelanggaran aturan memori.

## Instalasi komponen

Miri biasanya digunakan dengan toolchain nightly. Ikuti dokumentasi resmi untuk memasang komponen dan menjalankan test.

## Menjalankan test

Perintah umum:

    cargo miri test

Ketersediaan fitur dan dukungan target bergantung pada versi Miri.

## Apa yang dapat dibantu?

Miri dapat mendeteksi beberapa masalah seperti:
- Akses memori yang tidak valid.
- Penggunaan uninitialized data.
- Pelanggaran aliasing tertentu.
- Beberapa bentuk undefined behavior.

## Bukan bukti keamanan penuh

Lulus Miri tidak membuktikan program bebas dari seluruh bug atau undefined behavior. Gunakan bersama review, test, dan analisis lain.

## Latihan

Buat contoh kecil yang menggunakan raw pointer secara aman. Jalankan Miri dan dokumentasikan apa yang dapat serta tidak dapat dibuktikan oleh tool tersebut.
