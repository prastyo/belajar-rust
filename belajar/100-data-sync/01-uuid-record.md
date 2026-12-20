# UUID dan identitas record

UUID adalah identifier 128-bit yang umum digunakan untuk mengidentifikasi record lintas sistem.

## Kapan UUID berguna?

- Data dibuat di beberapa komputer atau layanan.
- Record perlu dikenali meskipun urutan baris berubah.
- Data disinkronkan dari file ke database.
- ID harus dibuat sebelum record disimpan ke server pusat.

## UUID bukan nomor urut

UUID tidak dimaksudkan untuk dibaca manusia seperti nomor transaksi. Simpan business key terpisah jika pengguna membutuhkan kode yang bermakna.

## Membuat UUID di Rust

Crate uuid menyediakan implementasi UUID. Periksa fitur yang diperlukan untuk generator dan format serialisasi.

## Stabilitas identitas

Jika data berasal dari spreadsheet, buat ID satu kali dan simpan kembali ke sumber. Jangan menghasilkan UUID baru pada setiap import karena sistem akan menganggap seluruh baris sebagai record baru.

## Validasi

Pastikan ID tidak kosong, unik, dan tidak berubah ketika record hanya berpindah posisi.

## Latihan

Rancang import CSV yang memiliki kolom UUID. Uji bahwa memindahkan urutan baris tidak mengubah identitas record.
