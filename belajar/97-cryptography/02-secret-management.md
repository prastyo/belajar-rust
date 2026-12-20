# Secret management dan rotasi credential

Secret adalah data sensitif seperti password database, API token, private key, dan credential layanan.

## Prinsip

- Jangan commit secret ke Git.
- Jangan menulis secret ke log.
- Batasi akses berdasarkan kebutuhan.
- Pisahkan secret antar environment.
- Rotasi secret secara terencana.
- Cabut secret yang tidak lagi digunakan.

## Environment variable

Environment variable dapat menjadi cara sederhana untuk memasukkan secret ke proses, tetapi aksesnya tetap perlu dibatasi. Jangan menganggap environment variable otomatis aman pada semua platform.

## Secret manager

Untuk production, pertimbangkan secret manager dari platform atau organisasi. Gunakan identity workload jika tersedia agar tidak perlu menyimpan credential jangka panjang.

## Rotasi tanpa downtime

Rancang periode ketika credential lama dan baru dapat diterima bersamaan:
1. Buat credential baru.
2. Distribusikan ke aplikasi.
3. Verifikasi koneksi dengan credential baru.
4. Cabut credential lama.
5. Pantau error setelah rotasi.

## Latihan

Buat prosedur rotasi password database untuk aplikasi Rust yang berjalan pada beberapa instance. Sertakan langkah rollback.
