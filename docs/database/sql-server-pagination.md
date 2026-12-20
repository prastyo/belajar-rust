# Pagination dan query SQL Server dari Rust

Pagination membatasi jumlah record yang dikirim database ke aplikasi.

## OFFSET/FETCH

SQL Server mendukung pola ORDER BY dengan OFFSET dan FETCH NEXT pada versi yang sesuai. Pastikan query memiliki urutan deterministik.

## Keyset pagination

Untuk tabel besar atau data yang terus bertambah, keyset pagination dapat lebih efisien daripada offset besar.

Contoh konsep:
- Simpan nilai key terakhir dari halaman sebelumnya.
- Query berikutnya mengambil key yang lebih besar dari cursor.
- Batasi jumlah record.

## Parameter

Nilai page size dan cursor harus divalidasi. Nama kolom sorting harus berasal dari allowlist, bukan input SQL mentah.

## Index

Index perlu mendukung filter dan urutan query. Periksa execution plan pada data yang representatif.

## Konsistensi

Jika data berubah saat pengguna berpindah halaman, offset pagination dapat melewati atau mengulang record. Tentukan apakah snapshot atau keyset pagination lebih sesuai.

## Latihan

Buat query daftar produk dengan filter buyer dan tanggal, lalu implementasikan pagination berbasis cursor yang stabil.
