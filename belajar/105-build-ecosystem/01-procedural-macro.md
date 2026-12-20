# Procedural macro: pengantar

Procedural macro adalah macro yang menerima token stream dan menghasilkan token stream baru. Berbeda dari macro_rules!, procedural macro ditulis sebagai fungsi Rust pada crate khusus.

## Jenis procedural macro

- Derive macro: menghasilkan implementasi trait untuk item.
- Attribute-like macro: mengubah item yang diberi atribut.
- Function-like macro: dipanggil seperti macro biasa tetapi memproses token.

## Crate khusus

Procedural macro harus didefinisikan dalam crate dengan konfigurasi proc-macro. Ekosistem sering menggunakan syn untuk parsing dan quote untuk menghasilkan token.

## Kapan diperlukan?

Gunakan ketika pola kode berulang tidak dapat diselesaikan dengan fungsi, generics, trait, atau macro_rules!.

## Risiko

Macro dapat menghasilkan error yang sulit dibaca dan membuat alur program tersembunyi. Dokumentasikan input, output, dan batasan macro.

## Latihan

Buat derive macro sederhana yang menghasilkan implementasi trait deskripsi untuk struct. Pisahkan crate macro dan crate pemakai.
