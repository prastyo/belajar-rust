# Autentikasi dan otorisasi REST API

Autentikasi menjawab pertanyaan "siapa pengguna ini?". Otorisasi menentukan "apa yang boleh dilakukan pengguna tersebut?".

## Autentikasi bukan otorisasi

Pengguna yang berhasil login belum tentu boleh mengakses seluruh resource. Setiap endpoint perlu memeriksa hak akses sesuai konteks.

## API key

API key sederhana dapat digunakan untuk komunikasi service-to-service pada kondisi tertentu. Simpan key sebagai secret, kirim melalui header yang sesuai, dan sediakan rotasi serta pencabutan key.

Jangan menaruh key pada query string karena URL dapat tersimpan di log, history, dan sistem perantara.

## Token

Token akses biasanya memiliki masa berlaku. Sistem perlu menentukan:
- Penerbit token.
- Audience atau penerima token.
- Masa berlaku.
- Algoritma dan cara verifikasi.
- Mekanisme rotasi key.
- Cara pencabutan atau pembatasan token.

Jangan membuat format token kriptografis sendiri. Gunakan library yang teruji dan ikuti standar yang sesuai.

## Password

Jangan menyimpan password dalam teks biasa atau menggunakan hash cepat seperti SHA-256 langsung untuk password. Gunakan password hashing khusus seperti Argon2id, bcrypt, atau scrypt dengan konfigurasi yang tepat.

## Prinsip least privilege

Berikan hak minimum yang diperlukan. Pisahkan role pembaca, operator, dan administrator jika sesuai kebutuhan sistem.

## Latihan desain

Rancang aturan akses untuk API produk: pengguna biasa dapat membaca, operator dapat mengubah stok, dan administrator dapat mengelola master produk. Dokumentasikan test otorisasi untuk setiap role.
