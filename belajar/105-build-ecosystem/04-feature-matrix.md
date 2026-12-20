# Menguji kombinasi Cargo features

Feature flags dapat menghasilkan banyak kombinasi build. Kombinasi tersebut perlu diuji agar fitur opsional tidak saling merusak.

## Kombinasi umum

    cargo check
    cargo check --no-default-features
    cargo check --all-features
    cargo test --all-features

## Feature yang saling eksklusif

Jika dua feature tidak dapat digunakan bersama, validasi kombinasi tersebut secara eksplisit dan berikan pesan error compile-time yang jelas.

## CI matrix

CI dapat menjalankan beberapa kombinasi feature pada job berbeda. Pilih kombinasi yang benar-benar didukung agar pipeline tidak terlalu lambat.

## Dokumentasi

Tuliskan:
- Feature default.
- Feature opsional.
- Dependency yang diaktifkan.
- Kombinasi yang tidak didukung.
- Contoh perintah build.

## Latihan

Buat crate dengan feature json dan csv. Uji build hanya json, hanya csv, keduanya, dan tanpa feature.
