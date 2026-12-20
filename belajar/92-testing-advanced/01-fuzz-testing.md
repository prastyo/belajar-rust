# Fuzz testing untuk parser dan input

Fuzz testing memberikan banyak input, termasuk input acak atau terstruktur, kepada program untuk menemukan panic, crash, atau perilaku yang tidak diharapkan.

## Kapan fuzzing berguna?

- Parser file.
- Decoder protokol.
- Validasi input.
- Fungsi yang menerima data tidak tepercaya.
- Komponen yang memiliki banyak kombinasi input.

## cargo-fuzz

cargo-fuzz adalah tool berbasis libFuzzer untuk fuzzing crate Rust. Ikuti dokumentasi proyek untuk instalasi dan konfigurasi target.

## Invariant

Sebelum fuzzing, tentukan sifat yang harus selalu benar:
- Parser tidak panic untuk input arbitrary.
- Ukuran hasil tidak melebihi batas.
- Data invalid menghasilkan error.
- Round-trip encode/decode mempertahankan nilai yang valid.

## Corpus

Corpus adalah kumpulan input yang digunakan fuzz target. Simpan kasus yang memicu bug sebagai regression test setelah diperbaiki.

## Latihan

Buat parser key=value sederhana dan fuzz input arbitrary. Pastikan parser mengembalikan Result untuk format invalid tanpa panic.
