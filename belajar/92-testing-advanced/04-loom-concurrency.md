# Menguji concurrency dengan Loom

Bug concurrency sering bergantung pada urutan eksekusi yang sulit direproduksi. Loom membantu mengeksplorasi berbagai kemungkinan interleaving pada model concurrency tertentu.

## Mengapa test biasa tidak cukup?

Test thread biasa hanya menjalankan sebagian urutan scheduling. Race condition dapat muncul sangat jarang dan sulit ditemukan.

## Loom

Loom menyediakan model untuk mengeksplorasi kemungkinan interleaving operasi concurrent. API dan batas dukungan perlu dipelajari dari dokumentasi versi yang digunakan.

## Kapan digunakan?

- Implementasi struktur data concurrent.
- Sinkronisasi lock.
- Atomic operation.
- Algoritma lock-free.
- Komponen yang memiliki invariant lintas thread.

## Batasan

Loom bukan pengganti seluruh test integrasi dan tidak otomatis memodelkan semua library eksternal.

## Latihan

Buat counter concurrent kecil dan definisikan invariant jumlah akhir. Gunakan Loom untuk mengeksplorasi urutan operasi dan mencari implementasi yang melanggar invariant.
