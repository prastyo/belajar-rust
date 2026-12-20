# HTTP caching, ETag, dan conditional request

HTTP caching mengurangi transfer data dan beban server ketika response dapat digunakan kembali.

## Cache-Control

Header Cache-Control menentukan kebijakan caching, misalnya public, private, max-age, dan no-store.

Pilih kebijakan berdasarkan sensitivitas dan sifat data. Response yang berisi data pribadi tidak boleh di-cache secara publik.

## ETag

ETag adalah validator yang mewakili versi resource. Client dapat mengirim If-None-Match untuk menanyakan apakah representasi berubah.

Jika belum berubah, server dapat mengembalikan 304 Not Modified tanpa mengirim ulang body.

## Last-Modified

Last-Modified dan If-Modified-Since menyediakan validasi berdasarkan waktu modifikasi. Ketepatannya bergantung pada resolusi timestamp dan perilaku server.

## Invalidation

Ketika data berubah, pastikan cache tidak menyajikan data usang melebihi toleransi bisnis.

## Latihan

Rancang caching untuk endpoint katalog produk. Tentukan apakah response public atau private, TTL, ETag, dan aturan invalidasi saat produk diperbarui.
