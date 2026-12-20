# Mengintegrasikan Rust dengan Python melalui PyO3

Rust dapat digunakan untuk membuat extension module Python. Pendekatan ini berguna ketika ada komponen komputasi yang perlu dioptimasi tetapi aplikasi Python ingin tetap dipertahankan.

## Kapan menggunakan?

- Fungsi CPU-bound yang sudah terbukti menjadi bottleneck.
- Library Rust ingin digunakan dari Python.
- Tim ingin memigrasikan satu komponen tanpa menulis ulang seluruh aplikasi.

## PyO3 dan maturin

PyO3 menyediakan binding antara Rust dan Python. Maturin membantu membangun dan mengemas extension module.

Periksa dokumentasi resmi untuk kompatibilitas versi Python, Rust, dan platform.

## Batas FFI

Perhatikan:
- Konversi tipe data.
- Ownership dan lifetime.
- Penanganan error lintas bahasa.
- Biaya menyalin data.
- GIL dan model concurrency Python.
- Packaging wheel untuk platform target.

## Strategi migrasi

Mulai dari satu fungsi dengan kontrak input-output sederhana. Ukur performa sebelum dan sesudah integrasi. Jangan memindahkan seluruh aplikasi hanya demi satu fungsi yang sedikit lebih cepat.

## Latihan

Buat fungsi penjumlahan atau transformasi data kecil di Rust, ekspor ke Python, dan bandingkan hasil serta waktu eksekusi dengan implementasi Python.
