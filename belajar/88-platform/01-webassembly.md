# Rust dan WebAssembly

WebAssembly (Wasm) adalah format instruksi biner portabel yang dapat dijalankan pada runtime atau browser yang mendukungnya.

## Kapan menggunakan Rust untuk Wasm?

- Komputasi intensif di browser.
- Library bersama antara backend dan frontend.
- Plugin sandboxed.
- Runtime server-side yang mendukung Wasm.

## Target wasm32

Rust menyediakan target seperti wasm32-unknown-unknown untuk modul Wasm tanpa asumsi sistem operasi tertentu.

Instal target melalui Rustup sesuai kebutuhan dan ikuti dokumentasi toolchain.

## wasm-bindgen

Ekosistem wasm-bindgen membantu menghubungkan Rust dan JavaScript pada browser. Tool seperti wasm-pack dapat membantu membangun dan mengemas modul.

## Batasan

Wasm pada browser tidak memiliki akses langsung ke seluruh API sistem operasi. Interaksi dengan DOM, file, dan jaringan dilakukan melalui API host atau JavaScript bindings.

## Latihan

Buat fungsi Rust sederhana yang menghitung nilai dan ekspor ke JavaScript menggunakan toolchain Wasm. Dokumentasikan langkah build dan cara menjalankannya di browser.
