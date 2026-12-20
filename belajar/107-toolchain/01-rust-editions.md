# Rust editions dan migrasi versi

Rust editions memungkinkan bahasa berkembang tanpa memaksa seluruh project berpindah perilaku pada waktu yang sama.

## Apa itu edition?

Edition adalah pilihan kompatibilitas bahasa yang ditentukan pada Cargo.toml. Edition bukan versi compiler.

## Mengatur edition

Contoh manifest:

    [package]
    name = "contoh"
    version = "0.1.0"
    edition = "2021"

Gunakan edition yang didukung toolchain proyek dan dokumentasikan pilihan tersebut.

## Migrasi edition

Rust menyediakan cargo fix dengan opsi edition untuk membantu migrasi beberapa perubahan sintaks dan lint.

Sebelum migrasi:
1. Commit kondisi project.
2. Jalankan seluruh test.
3. Baca panduan edition.
4. Jalankan tool migrasi.
5. Review seluruh diff.
6. Jalankan test dan Clippy kembali.

## Jangan mengubah edition tanpa review

Tool otomatis membantu, tetapi tidak menggantikan pemahaman perubahan semantik atau perilaku kode.

## Latihan

Buat project kecil dengan edition yang digunakan repository, baca panduan migrasi edition berikutnya, lalu lakukan migrasi pada branch terpisah.
