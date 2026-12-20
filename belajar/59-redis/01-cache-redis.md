# Integrasi cache Redis

Redis adalah penyimpanan data in-memory yang sering digunakan untuk cache, session, rate limiting, dan koordinasi antar layanan.

## Kapan Redis berguna?

- Data sering dibaca dan relatif jarang berubah.
- Hasil query mahal dapat digunakan ulang.
- Diperlukan shared cache antar beberapa instance.
- Diperlukan primitive seperti counter atau TTL.

## Pilihan crate

Ekosistem Rust memiliki crate redis untuk berkomunikasi dengan Redis. Periksa dokumentasi dan dukungan async yang sesuai dengan arsitektur aplikasi.

## Pola cache-aside

1. Cari key pada Redis.
2. Jika ada, kembalikan data.
3. Jika tidak ada, ambil dari database.
4. Simpan hasil dengan TTL.
5. Kembalikan data.

## Key design

Buat key yang konsisten dan memiliki namespace, misalnya:

    produk:detail:TAS-01

Jangan memasukkan data sensitif ke key. Tentukan versi key jika format cache berubah.

## Kegagalan cache

Cache sebaiknya tidak menjadi single point of failure jika database masih dapat melayani request. Tentukan apakah aplikasi akan fallback ke database atau menolak request ketika Redis gagal.

## Latihan

Rancang cache untuk detail produk. Tentukan key, TTL, invalidasi saat produk berubah, dan perilaku ketika Redis tidak tersedia.
