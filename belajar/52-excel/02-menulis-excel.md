# Membuat file Excel XLSX dengan Rust

Untuk membuat workbook XLSX, salah satu library yang dapat dipelajari adalah rust_xlsxwriter.

## Dependency

Tambahkan crate rust_xlsxwriter pada Cargo.toml sesuai versi yang tersedia. Baca dokumentasi untuk API workbook, worksheet, format cell, dan penanganan error.

## Konsep workbook

Workbook terdiri dari:
- Worksheet: lembar kerja.
- Cell: lokasi baris dan kolom.
- Format: pengaturan tampilan seperti angka, warna, dan border.
- Formula: ekspresi yang dihitung oleh aplikasi spreadsheet.

## Alur pembuatan file

1. Buat workbook.
2. Tambahkan worksheet.
3. Tulis header.
4. Tulis data per baris.
5. Terapkan format seperlunya.
6. Simpan workbook.
7. Tangani error ketika file tidak dapat dibuat.

## Perhatikan tipe data

Simpan angka sebagai numeric cell, tanggal dengan format tanggal yang sesuai, dan kode yang memiliki leading zero sebagai teks jika nol di depan harus dipertahankan.

## Formula dan hasil kalkulasi

Library penulis workbook dapat menulis formula, tetapi hasil formula biasanya dihitung oleh aplikasi spreadsheet ketika file dibuka. Jangan mengasumsikan semua pembaca file akan menghitung formula dengan cara yang sama.

## File besar

Untuk export data besar:
- Hindari menyimpan salinan data yang tidak diperlukan.
- Tulis baris secara bertahap.
- Batasi format cell yang berulang jika berdampak pada ukuran file.
- Uji hasil pada aplikasi spreadsheet yang digunakan pengguna.

## Latihan

Buat workbook laporan stok dengan header kode, nama, dan stok. Terapkan format angka pada stok dan simpan sebagai laporan.xlsx.

## Referensi

- https://docs.rs/rust_xlsxwriter/
