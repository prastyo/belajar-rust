# Koneksi ODBC dan DSN untuk SQL Server

ODBC menyediakan lapisan standar untuk mengakses database melalui driver. Aplikasi Rust dapat menggunakan crate ODBC seperti odbc-api.

## DSN dan connection string

DSN menyimpan konfigurasi koneksi pada sistem. Connection string dapat menentukan driver, server, database, dan opsi koneksi secara langsung.

Jangan menyimpan password pada file yang di-commit atau menampilkan connection string lengkap di log.

## Komponen Windows

Pada Windows, periksa:
- Microsoft ODBC Driver yang terpasang.
- Arsitektur driver dan aplikasi.
- DSN pada ODBC Data Source Administrator.
- Hak akses service account.
- Firewall dan konektivitas server.

## Komponen Linux

Pada Linux, driver manager seperti unixODBC dan driver Microsoft perlu dipasang serta dikonfigurasi sesuai distribusi.

## Koneksi TLS

Aktifkan enkripsi koneksi dan validasi sertifikat sesuai kebijakan organisasi. Jangan menonaktifkan verifikasi sertifikat hanya untuk mengatasi error konfigurasi.

## Pooling

Periksa apakah pooling disediakan oleh driver manager atau library. Tetapkan batas koneksi dan timeout agar aplikasi tidak menghabiskan koneksi SQL Server.

## Latihan

Buat checklist koneksi dari aplikasi Rust ke SQL Server pada environment development. Uji koneksi gagal, credential salah, database tidak ditemukan, dan TLS tidak valid.
