# Cross-compilation dan target platform

Cross-compilation adalah proses membangun program pada satu platform untuk dijalankan pada platform lain.

## Target triple

Target Rust mengidentifikasi arsitektur, vendor, sistem operasi, dan ABI. Contoh target berbeda untuk Linux x86_64, Windows x86_64, dan ARM.

## Melihat target terpasang

    rustup target list --installed

Menambahkan target:

    rustup target add x86_64-unknown-linux-gnu

Nama target di atas hanya contoh. Pilih target sesuai sistem tujuan.

## Build untuk target

    cargo build --target x86_64-unknown-linux-gnu --release

Cross-compilation mungkin memerlukan linker dan library sistem untuk target. Memasang target Rust saja belum tentu cukup.

## Native dependency

Crate yang membungkus library C atau menggunakan build script dapat membutuhkan toolchain tambahan. Periksa dokumentasi dependency dan konfigurasi linker.

## Container dan CI

Untuk hasil yang konsisten, bangun artifact pada lingkungan yang mendekati target deployment atau gunakan toolchain cross yang teruji.

## Latihan

Build aplikasi CLI untuk target platform lain. Catat target triple, linker, library tambahan, dan cara menguji binary hasil build.
