# Metodologi benchmark yang benar

Benchmark digunakan untuk membandingkan performa implementasi. Hasil yang tidak terkontrol dapat menyesatkan.

## Tentukan pertanyaan

Contoh pertanyaan:
- Apakah parsing streaming mengurangi penggunaan memori?
- Apakah HashMap lebih sesuai daripada Vec untuk pola pencarian tertentu?
- Apakah pemrosesan paralel mempercepat dataset besar?

Hindari benchmark tanpa hipotesis yang jelas.

## Kontrol lingkungan

Catat:
- CPU dan jumlah core.
- RAM.
- Sistem operasi.
- Versi Rust dan dependency.
- Profil build.
- Ukuran dan bentuk input.
- Kondisi mesin saat benchmark.

## Hindari kesalahan umum

- Mengukur build debug lalu menyimpulkan performa production.
- Mengukur hanya satu kali.
- Menggunakan input terlalu kecil.
- Mengabaikan biaya alokasi dan setup.
- Membandingkan algoritma dengan hasil yang berbeda.
- Mengabaikan variasi hasil.

## Latency dan throughput

Latency mengukur waktu satu operasi. Throughput mengukur jumlah operasi per satuan waktu. Sistem dapat memiliki throughput tinggi tetapi latency tail yang buruk.

## Gunakan benchmark yang sesuai

Criterion cocok untuk benchmark fungsi. Untuk aplikasi layanan, gunakan load test yang mewakili pola request nyata dan ukur p50, p95, serta p99.

## Latihan

Buat hipotesis performa, tentukan input, jalankan benchmark beberapa kali, lalu tulis kesimpulan berdasarkan hasil dan keterbatasannya.
