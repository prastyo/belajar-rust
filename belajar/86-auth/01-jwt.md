# Token JWT dan validasi klaim

JSON Web Token (JWT) adalah format token yang membawa claims. JWT yang ditandatangani dapat diverifikasi untuk memastikan integritas, tetapi payload-nya tidak otomatis terenkripsi.

## Struktur JWT

JWT compact biasanya terdiri dari:
- Header.
- Payload.
- Signature.

Jangan menyimpan password atau data rahasia pada payload JWT karena isi token dapat dibaca oleh pemegang token.

## Validasi wajib

Saat menerima token, server perlu memeriksa:
- Signature.
- Algoritma yang diizinkan.
- Issuer.
- Audience.
- Expiration.
- Not-before jika digunakan.
- Jenis token dan konteks pemakaiannya.

Jangan menerima algoritma hanya berdasarkan nilai yang diberikan token tanpa kebijakan server.

## Access token dan refresh token

Access token biasanya berumur pendek. Refresh token memiliki kebijakan penyimpanan, rotasi, dan pencabutan yang berbeda.

## Library

Gunakan library JWT yang teruji dan ikuti dokumentasi versi yang dipakai. Jangan membuat implementasi kriptografi sendiri.

## Latihan

Rancang alur access token untuk API internal. Tentukan claims, expiry, audience, rotasi signing key, dan respons ketika token tidak valid.
