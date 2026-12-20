# Integrasi Rust dengan SQL Server melalui ODBC

Materi ini ditujukan bagi developer yang menggunakan Microsoft SQL Server dan ingin mengaksesnya dari aplikasi Rust.

## Mengapa ODBC?

ODBC adalah standar antarmuka akses database. Pada lingkungan Windows, ODBC dapat digunakan untuk menghubungkan aplikasi ke SQL Server melalui driver Microsoft.

Di Rust, crate seperti `odbc-api` menyediakan API untuk menggunakan ODBC. Pastikan versi crate dan driver ODBC sesuai dengan sistem operasi dan versi SQL Server yang digunakan.

## Komponen yang diperlukan

1. SQL Server yang dapat dijangkau aplikasi.
2. Microsoft ODBC Driver for SQL Server yang sesuai dengan OS.
3. Data Source Name (DSN) atau connection string.
4. Driver manager ODBC yang sesuai pada platform.
5. Crate Rust untuk akses ODBC.

## Hal yang harus diverifikasi sebelum implementasi

- Versi driver ODBC yang terpasang.
- Arsitektur aplikasi (x64 atau x86) dan driver.
- Mode autentikasi SQL Server.
- Enkripsi koneksi dan validasi sertifikat.
- Hak akses akun database.
- Firewall dan jaringan.
- Tipe data SQL Server yang digunakan.

## Parameter binding

Selalu gunakan parameter binding untuk nilai input. Jangan menyusun query dengan menggabungkan string dari pengguna karena dapat menyebabkan SQL injection.

## Connection string dan secret

Jangan menulis password langsung pada source code atau file yang di-commit. Simpan credential pada secret store atau environment yang aman. Hindari mencetak connection string lengkap ke log.

## Transaksi dan resource

Pastikan transaksi di-commit atau di-rollback dengan benar. Tutup cursor dan koneksi sesuai pola RAII library yang digunakan. Jangan menahan koneksi terlalu lama.

## Perhatian untuk SQL Server lama

SQL Server 2014 memiliki perbedaan fitur dan tipe data dibanding versi baru. Uji query pada server target, jangan mengasumsikan fitur SQL Server terbaru tersedia.

## Rencana implementasi

Sebelum memilih crate dan menulis kode:
1. Buat program koneksi minimal.
2. Jalankan query parameter sederhana.
3. Uji pembacaan tipe data yang digunakan aplikasi.
4. Uji transaksi dan rollback.
5. Ukur performa dengan pola penggunaan nyata.
6. Uji kegagalan jaringan dan kredensial.

## Referensi

- <https://learn.microsoft.com/sql/connect/odbc/download-odbc-driver-for-sql-server>
- <https://docs.rs/odbc-api/>
- <https://learn.microsoft.com/sql/odbc/reference/odbc-overview>
