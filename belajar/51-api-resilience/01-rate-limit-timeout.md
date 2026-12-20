# Rate limiting dan timeout

Layanan backend perlu membatasi penggunaan resource agar satu client tidak menghabiskan kapasitas server.

## Rate limiting

Rate limiting membatasi jumlah request dalam periode tertentu. Algoritma yang umum:
- Fixed window.
- Sliding window.
- Token bucket.
- Leaky bucket.

Pilih algoritma berdasarkan kebutuhan burst, fairness, dan kompleksitas implementasi.

## Timeout

Setiap operasi jaringan sebaiknya memiliki timeout yang masuk akal. Tanpa timeout, request dapat menahan resource terlalu lama.

Tentukan timeout secara terpisah untuk:
- Koneksi.
- Pembacaan response.
- Seluruh request.
- Operasi database.

## Retry dan exponential backoff

Retry dapat membantu menghadapi kegagalan sementara. Gunakan batas percobaan dan jeda yang meningkat. Tambahkan jitter agar banyak client tidak mengulang request pada waktu yang sama.

Jangan retry operasi yang tidak idempotent tanpa mekanisme perlindungan duplikasi.

## Circuit breaker

Circuit breaker dapat menghentikan sementara request ke layanan yang terus gagal, memberi kesempatan layanan pulih, dan mencegah kegagalan berantai.

## Latihan

Rancang kebijakan timeout, retry, dan rate limit untuk endpoint pencarian produk. Tentukan response ketika batas terlampaui dan metrik yang perlu dipantau.
