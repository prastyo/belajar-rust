# TLS, HTTPS, dan sertifikat

TLS melindungi komunikasi jaringan dengan enkripsi, integritas, dan autentikasi server.

## HTTPS

HTTPS adalah HTTP yang berjalan di atas TLS. Client memverifikasi sertifikat server berdasarkan trust store dan nama host.

## Sertifikat

Sertifikat mengikat identitas server dengan public key. Sertifikat harus valid, belum kedaluwarsa, dan sesuai nama host yang diakses.

## Jangan mematikan verifikasi sertifikat

Menonaktifkan certificate verification membuat koneksi rentan terhadap man-in-the-middle. Untuk sertifikat internal, atur trust store atau CA yang benar.

## TLS pada layanan Rust

Ekosistem Rust memiliki beberapa implementasi TLS dan integrasi dengan HTTP client/server. Pilih berdasarkan kompatibilitas platform, kebutuhan native library, dan kebijakan organisasi.

## Secret dan private key

Private key harus disimpan dengan akses terbatas. Jangan commit ke Git atau memasukkannya ke image container.

## Latihan

Konfigurasikan HTTP client untuk mengakses endpoint HTTPS. Uji perilaku ketika sertifikat tidak dipercaya dan jelaskan mengapa verifikasi harus tetap aktif.
