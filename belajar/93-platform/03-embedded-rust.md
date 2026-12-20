# Pengantar embedded Rust

Embedded Rust digunakan untuk mengembangkan firmware pada microcontroller dan perangkat dengan resource terbatas.

## Perbedaan dari aplikasi desktop

- Tidak selalu tersedia sistem operasi.
- Memori dan CPU terbatas.
- I/O dilakukan melalui peripheral.
- Debugging dapat membutuhkan probe hardware.
- Build membutuhkan target dan linker khusus.

## no_std

Aplikasi embedded sering menggunakan atribut no_std karena tidak memakai standard library yang bergantung pada sistem operasi.

Core menyediakan tipe dan trait dasar, sedangkan fungsi seperti filesystem dan thread tidak tersedia seperti pada aplikasi desktop.

## HAL dan PAC

- PAC (Peripheral Access Crate) menyediakan akses register peripheral.
- HAL (Hardware Abstraction Layer) menyediakan API yang lebih mudah digunakan.

## Perangkat dan toolchain

Pilih board, target triple, linker, probe, dan runtime sesuai hardware. Ikuti dokumentasi board dan ekosistem embedded Rust.

## Latihan

Pilih satu board yang didukung embedded Rust. Siapkan toolchain dan jalankan contoh LED blink dari dokumentasi board.
