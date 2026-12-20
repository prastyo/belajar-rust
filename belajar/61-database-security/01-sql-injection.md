# SQL injection dan keamanan query database

SQL injection terjadi ketika input pengguna diperlakukan sebagai bagian dari sintaks SQL, bukan sebagai data.

## Pola berbahaya

Menyusun query dengan format string dari input pengguna dapat mengubah arti query. Hindari pola tersebut meskipun input terlihat sederhana.

## Parameterized query

Gunakan parameter binding dari driver database:

- Query SQL disimpan sebagai statement.
- Nilai pengguna dikirim sebagai parameter terpisah.
- Driver menangani encoding nilai sesuai protokol.

Parameter binding tidak selalu dapat digunakan untuk nama tabel atau kolom. Untuk identifier dinamis, gunakan allowlist yang ditentukan aplikasi.

## Least privilege

Akun aplikasi sebaiknya hanya memiliki izin yang diperlukan. Jangan menggunakan akun database administrator untuk koneksi aplikasi sehari-hari.

## Stored procedure

Stored procedure tidak otomatis aman jika di dalamnya tetap menyusun dynamic SQL dari input tanpa validasi dan parameterisasi.

## Error database

Jangan mengembalikan query lengkap, connection string, atau detail server kepada client. Catat detail teknis di log yang terlindungi dan kirim pesan umum yang aman.

## Latihan

Periksa contoh query yang menggunakan format string. Ubah menjadi parameter binding dan buat test yang memuat input dengan karakter kutip.
