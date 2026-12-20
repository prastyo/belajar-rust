# CORS dan keamanan browser

Cross-Origin Resource Sharing (CORS) adalah mekanisme browser yang mengatur apakah halaman dari origin tertentu boleh membaca response dari server lain.

## Apa itu origin?

Origin terdiri dari scheme, host, dan port. Dua URL dengan salah satu komponen berbeda dapat dianggap berbeda origin.

## Preflight request

Untuk jenis request tertentu, browser mengirim OPTIONS preflight sebelum request utama. Server perlu merespons origin, method, dan header yang diizinkan.

## Konfigurasi aman

- Izinkan origin yang memang diperlukan.
- Batasi method dan header.
- Hindari wildcard ketika credential digunakan.
- Jangan menganggap CORS sebagai autentikasi.
- Validasi otorisasi pada server untuk setiap request.

## CORS bukan firewall

CORS membatasi akses yang dilakukan browser. Client non-browser seperti curl tetap dapat mengirim request. Karena itu, keamanan API harus tetap menggunakan autentikasi, otorisasi, dan validasi.

## Latihan

Rancang konfigurasi CORS untuk frontend development dan production. Tentukan daftar origin, method, header, serta kebijakan credential.
