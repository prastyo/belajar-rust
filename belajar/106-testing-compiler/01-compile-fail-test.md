# Compile-fail test dan UI test

Sebagian library Rust sengaja menggunakan sistem tipe untuk menolak penggunaan yang tidak valid. Compile-fail test memastikan contoh yang seharusnya gagal tetap ditolak compiler.

## Mengapa perlu?

- API type-state.
- Macro.
- Trait bound.
- Lifetime constraint.
- Error compile-time yang menjadi bagian dokumentasi.

## Trybuild

Crate trybuild dapat digunakan untuk menguji contoh source yang diharapkan gagal dikompilasi atau menghasilkan diagnostic tertentu.

Periksa dokumentasi versi crate untuk setup dan cara memperbarui expected stderr.

## Jangan bergantung pada pesan error yang terlalu spesifik

Diagnostic compiler dapat berubah antar versi. Test sebaiknya memeriksa perilaku yang relevan dan menggunakan toolchain yang konsisten.

## Latihan

Buat type-state API yang melarang pemanggilan method sebelum koneksi siap. Tambahkan UI test yang memastikan pemanggilan tidak valid gagal dikompilasi.
