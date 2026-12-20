# Metrics dan health check layanan

Metrics membantu memantau kondisi aplikasi dari waktu ke waktu. Health check membantu platform mengetahui apakah proses masih berjalan dan siap menerima request.

## Jenis health check

- Liveness: apakah proses masih hidup dan tidak macet.
- Readiness: apakah aplikasi siap menerima traffic.
- Startup: apakah proses startup sudah selesai.

Jangan membuat liveness bergantung pada database secara langsung jika kegagalan database seharusnya tidak menyebabkan platform me-restart aplikasi tanpa henti.

## Metrics penting

- Jumlah request.
- Latency request.
- Jumlah error.
- Jumlah request aktif.
- Penggunaan CPU dan memori.
- Durasi query database.
- Jumlah job berhasil dan gagal.

## Histogram latency

Histogram membantu melihat distribusi latency dan menghitung percentile seperti p50, p95, dan p99. Rata-rata saja dapat menyembunyikan request yang sangat lambat.

## Label metrics

Hindari label dengan cardinality tinggi seperti user ID atau request ID. Label yang terlalu banyak dapat membebani sistem metrics.

## Latihan

Tentukan metrics untuk layanan API produk. Pisahkan liveness dan readiness, lalu dokumentasikan kondisi yang membuat layanan tidak siap menerima traffic.
