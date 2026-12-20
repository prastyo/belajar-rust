# Testing database dan repository pattern

Repository pattern memisahkan logika bisnis dari detail akses database. Tujuannya membuat kode lebih mudah diuji dan perubahan storage lebih terkendali.

## Batas tanggung jawab

- Handler menerima request dan membentuk response.
- Service menjalankan aturan bisnis.
- Repository mengakses database.
- Model domain mewakili konsep bisnis.

Tidak semua proyek membutuhkan banyak lapisan. Gunakan abstraksi sesuai kompleksitas, bukan sekadar mengikuti pola.

## Test dengan database sementara

SQLite in-memory dapat digunakan untuk beberapa test yang cepat. Namun, perilaku SQL dan tipe data dapat berbeda dengan database production.

Jika production memakai SQL Server, test integrasi penting harus dijalankan juga pada SQL Server dengan versi dan konfigurasi yang representatif.

## Test isolation

Setiap test sebaiknya memiliki data sendiri. Gunakan transaction rollback, database sementara, atau schema terpisah sesuai kemampuan database.

## Test repository

Uji:
- Insert berhasil.
- Data ditemukan.
- Data tidak ditemukan.
- Update mengubah field yang benar.
- Constraint unik ditangani.
- Transaksi gagal tidak meninggalkan data parsial.

## Latihan

Buat trait repository untuk produk dan implementasi SQLite. Uji service menggunakan implementasi tersebut, lalu dokumentasikan perbedaan test unit dan integration.
