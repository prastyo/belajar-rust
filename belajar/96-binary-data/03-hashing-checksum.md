# Hashing, checksum, dan integritas file

Hashing mengubah input dengan panjang bebas menjadi digest berukuran tetap. Penggunaan hashing berbeda tergantung tujuan.

## Checksum

Checksum digunakan untuk mendeteksi perubahan data yang tidak disengaja. CRC32 sering digunakan untuk pemeriksaan integritas sederhana, bukan untuk keamanan kriptografis.

## Cryptographic hash

SHA-256 menghasilkan digest kriptografis yang umum digunakan untuk verifikasi integritas. Hash kriptografis bukan enkripsi dan tidak dapat digunakan untuk memulihkan data asli.

## Password hashing

Jangan menyimpan password menggunakan SHA-256 langsung. Gunakan algoritma khusus password seperti Argon2id, bcrypt, atau scrypt dengan salt dan parameter yang tepat.

## Streaming file

Untuk file besar, hitung hash secara bertahap per chunk agar seluruh file tidak perlu dimuat ke memori.

## Latihan

Hitung SHA-256 file menggunakan crate yang sesuai, simpan digest, lalu verifikasi apakah file berubah setelah satu byte dimodifikasi.
