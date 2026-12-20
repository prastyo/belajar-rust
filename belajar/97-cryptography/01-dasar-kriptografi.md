# Dasar kriptografi untuk developer Rust

Kriptografi digunakan untuk menjaga kerahasiaan, integritas, dan autentikasi data. Jangan membuat algoritma kriptografi sendiri.

## Konsep utama

- Encryption: menjaga kerahasiaan dengan mengubah plaintext menjadi ciphertext.
- Hashing: menghasilkan digest untuk verifikasi atau kebutuhan lain.
- MAC: memastikan integritas dan autentikasi pesan menggunakan secret.
- Digital signature: memverifikasi bahwa data ditandatangani oleh pemegang private key.

## Encryption vs hashing

Encryption dapat dibalik menggunakan key yang sesuai. Hashing dirancang satu arah dan tidak memiliki proses decrypt.

## Nonce dan IV

Beberapa mode enkripsi membutuhkan nonce atau initialization vector yang harus digunakan sesuai aturan algoritma. Penggunaan ulang nonce pada konteks tertentu dapat merusak keamanan.

## Library

Gunakan library kriptografi yang diaudit dan API tingkat tinggi. Periksa dokumentasi, mode, key management, dan kebijakan organisasi.

## Key management

Keamanan tidak hanya bergantung pada algoritma. Penyimpanan, rotasi, backup, akses, dan pencabutan key sama pentingnya.

## Latihan

Buat desain penyimpanan file terenkripsi. Dokumentasikan algoritma, key source, nonce, format metadata, rotasi key, dan cara pemulihan.
