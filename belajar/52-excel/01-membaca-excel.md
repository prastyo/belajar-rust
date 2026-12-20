# Membaca file Excel dengan Rust

Rust dapat membaca file spreadsheet menggunakan crate pihak ketiga. Salah satu library yang dikenal untuk membaca berbagai format spreadsheet adalah calamine.

## Kebutuhan

Tambahkan dependency calamine pada Cargo.toml sesuai versi yang tersedia pada crates.io. Periksa dokumentasi versi yang dipakai karena API dapat berkembang.

## Alur membaca workbook

Secara umum:
1. Buka file workbook.
2. Pilih worksheet berdasarkan nama atau indeks.
3. Ambil range cell.
4. Baca nilai setiap cell.
5. Validasi dan ubah nilai menjadi tipe domain aplikasi.

## Jangan menganggap semua cell memiliki tipe yang sama

Cell spreadsheet dapat berisi teks, angka, tanggal, formula, atau kosong. Nilai yang terlihat pada Excel belum tentu disimpan dengan tipe yang sama pada file.

Saat membaca:
- Periksa tipe cell.
- Tangani cell kosong.
- Validasi angka sebelum mengubahnya menjadi integer.
- Jangan menganggap nomor serial tanggal sebagai teks tanggal.
- Periksa formula dan cached value sesuai kebutuhan.

## File besar

Untuk workbook besar, pertimbangkan ukuran range dan penggunaan memori. Hindari menyalin seluruh isi worksheet ke beberapa struktur sementara jika tidak diperlukan.

## Format file

Pastikan library mendukung format yang digunakan, misalnya XLSX, XLS, XLSB, atau ODS. Uji file nyata dari sumber data karena fitur workbook dapat berbeda.

## Latihan

Buat program yang membaca worksheet bernama Data, mengambil kolom kode dan jumlah, lalu menolak baris dengan kode kosong atau jumlah tidak valid.

## Referensi

- https://docs.rs/calamine/
