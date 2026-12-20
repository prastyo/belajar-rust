# Studi kasus: monitoring layanan

Aplikasi monitoring mengumpulkan status beberapa service dan menampilkan ringkasan kondisi.

## Komponen

- Health checker.
- Scheduler.
- HTTP client.
- Penyimpanan hasil.
- API untuk membaca status.
- Dashboard atau CLI.

## Status pemeriksaan

Bedakan:
- Healthy.
- Degraded.
- Unavailable.
- Unknown.

Jangan menyamakan timeout dengan service pasti mati; catat jenis kegagalan.

## Interval dan timeout

Tentukan interval polling dan timeout per service. Hindari polling terlalu sering hingga membebani layanan yang dipantau.

## Histori

Simpan timestamp, durasi, status, dan error category. Batasi retensi agar data monitoring tidak tumbuh tanpa batas.

## Alert

Gunakan ambang dan durasi untuk mengurangi alert palsu. Sertakan instruksi tindakan pada alert.

## Latihan

Buat monitoring CLI untuk tiga endpoint health. Tampilkan status, latency, dan ringkasan kegagalan.
