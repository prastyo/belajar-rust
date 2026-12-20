# Encoding CSV, BOM, dan Unicode

CSV adalah format teks, sehingga encoding memengaruhi cara karakter dibaca.

## UTF-8

UTF-8 menjadi pilihan umum untuk pertukaran data. File UTF-8 dapat memiliki BOM di awal file, walaupun BOM tidak selalu diperlukan.

## BOM

Jika parser tidak menghapus BOM, nama kolom pertama dapat terbaca dengan karakter tambahan sehingga pencocokan header gagal.

Periksa byte awal file dan normalisasi header sebelum memproses data.

## Windows legacy encoding

File yang dibuat aplikasi lama dapat menggunakan encoding seperti Windows-1252 atau code page lain. Jangan menganggap seluruh file CSV menggunakan UTF-8.

## Strategi

1. Tentukan encoding yang diharapkan dari sumber.
2. Deteksi atau konfirmasi encoding bila tidak diketahui.
3. Decode ke String UTF-8 internal.
4. Validasi karakter yang tidak dapat dikonversi.
5. Catat sumber dan aturan konversi.

## Newline dan delimiter

Perhatikan perbedaan CRLF dan LF, delimiter koma atau titik koma, serta quoted field yang dapat berisi newline.

## Latihan

Buat proses import CSV UTF-8 dengan dan tanpa BOM. Tambahkan test untuk header yang mengandung karakter Unicode dan file dengan encoding yang tidak valid.
