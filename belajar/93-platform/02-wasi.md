# Rust dan WASI

WebAssembly System Interface (WASI) menyediakan interface standar agar modul Wasm dapat berinteraksi dengan kemampuan sistem seperti filesystem dan input-output melalui host runtime.

## WASI dan browser

Wasm pada browser berinteraksi dengan Web API melalui JavaScript atau binding. WASI lebih berorientasi pada kemampuan sistem yang disediakan runtime di luar browser.

## Target

Rust menyediakan target Wasm yang berkaitan dengan WASI. Target dan versi WASI yang digunakan perlu disesuaikan dengan runtime tujuan.

## Capability security

Runtime WASI dapat membatasi akses modul terhadap filesystem dan resource lain. Berikan hanya capability yang diperlukan.

## Kegunaan

- Plugin.
- Tool CLI portable.
- Eksekusi sandbox.
- Komponen server-side yang membutuhkan isolasi.

## Latihan

Build program Rust sederhana untuk target WASI dan jalankan pada runtime yang mendukung target tersebut. Dokumentasikan capability filesystem yang diberikan.
