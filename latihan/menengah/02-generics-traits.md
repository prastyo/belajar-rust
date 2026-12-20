# Latihan menengah: generics dan traits

## Soal 1 — Fungsi generik

Buat fungsi yang mengembalikan elemen pertama dari slice dan menghasilkan Option.

## Soal 2 — Struct generik

Buat struct Pasangan<T> yang menyimpan dua nilai dengan tipe yang sama. Tambahkan method untuk menukar posisi nilai.

## Soal 3 — Trait

Buat trait Ringkasan dengan method yang mengembalikan String. Implementasikan untuk Produk dan Pesanan.

## Soal 4 — Trait bound

Buat fungsi generik yang menerima tipe Display dan mencetak nilainya.

## Soal 5 — Trait object

Simpan beberapa implementor trait Ringkasan ke dalam Vec<Box<dyn Ringkasan>>. Iterasi dan tampilkan ringkasan.

## Soal 6 — Associated type

Buat trait koleksi sederhana dengan associated type untuk item yang dihasilkan iterator.

## Kriteria penilaian

- Generic tidak dibatasi secara berlebihan.
- Trait menggambarkan perilaku yang jelas.
- Trait object digunakan ketika dynamic dispatch memang dibutuhkan.
- Test mencakup beberapa tipe implementor.
