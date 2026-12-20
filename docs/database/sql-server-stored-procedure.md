# Memanggil stored procedure SQL Server dari Rust

Stored procedure sering digunakan pada aplikasi yang memiliki aturan bisnis atau proses data di sisi database.

## Parameter

Gunakan mekanisme binding parameter dari driver. Hindari menyusun EXEC statement dengan menggabungkan input pengguna.

## Output parameter

Driver dan API yang digunakan perlu mendukung cara membaca output parameter. Periksa dokumentasi crate dan ODBC driver.

## Result set

Stored procedure dapat mengembalikan satu atau beberapa result set. Pastikan aplikasi membaca seluruh hasil sesuai kontrak.

## Transaksi

Tentukan apakah transaksi dikelola oleh stored procedure atau aplikasi. Hindari transaksi bertingkat yang perilakunya tidak dipahami.

## Error handling

SQL Server dapat mengembalikan error melalui driver. Bedakan error koneksi, error SQL, timeout, dan error bisnis yang sengaja dikembalikan procedure.

## Kontrak

Dokumentasikan:
- Nama procedure.
- Parameter input.
- Parameter output.
- Result set.
- Error yang mungkin terjadi.
- Hak akses database.

## Latihan

Rancang wrapper Rust untuk stored procedure pencarian produk. Definisikan parameter, output, dan test integrasi pada SQL Server.
