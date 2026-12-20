# Bulk import dan batch processing SQL Server

Memasukkan data dalam jumlah besar membutuhkan strategi yang mempertimbangkan throughput, log transaksi, lock, dan penggunaan memori.

## Pilihan pendekatan

- Parameterized insert dalam batch.
- Bulk copy API.
- Staging table.
- File import yang diproses server.
- Stored procedure untuk transformasi set-based.

Pilih berdasarkan format data, izin server, jaringan, dan kemampuan driver.

## Batch size

Batch terlalu kecil menambah round trip. Batch terlalu besar dapat memperbesar transaksi dan penggunaan memori. Ukur beberapa ukuran batch pada data representatif.

## Staging table

Untuk proses import kompleks, masukkan data ke staging table, validasi, lalu pindahkan ke tabel utama dalam transaksi yang sesuai.

## Idempotency

Gunakan key unik atau batch ID agar import yang diulang tidak menggandakan data.

## Rekonsiliasi

Catat jumlah record dibaca, diterima, ditolak, dan disimpan. Simpan alasan penolakan agar data dapat diperbaiki.

## Latihan

Rancang proses import 100 ribu baris CSV ke SQL Server. Tentukan batch size awal, staging, transaksi, retry, dan rekonsiliasi.
