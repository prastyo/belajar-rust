# Memilih pola integrasi lintas bahasa

Tidak ada satu pola integrasi yang selalu terbaik. Pilih berdasarkan kebutuhan komunikasi, performa, kompleksitas deployment, dan batas ownership.

## HTTP API

Cocok untuk:
- Service berjalan terpisah.
- Banyak client.
- Deployment independen.
- Kontrak JSON yang mudah diuji.

Trade-off:
- Latency jaringan.
- Operasional service tambahan.
- Timeout dan retry perlu dirancang.

## CLI atau subprocess

Cocok untuk:
- Batch job.
- Pemrosesan file.
- Pekerjaan terjadwal.
- Proses dengan input-output sederhana.

Trade-off:
- Biaya startup proses.
- Manajemen exit code dan timeout.
- Format komunikasi perlu ditentukan.

## FFI atau native binding

Cocok untuk:
- Kebutuhan latency rendah.
- Akses library native.
- Fungsi yang dipanggil sangat sering dalam satu proses.

Trade-off:
- Ownership dan lifetime lintas bahasa.
- ABI dan packaging.
- Debugging lebih kompleks.
- Risiko memory safety pada batas unsafe.

## Message queue

Cocok untuk:
- Pekerjaan asynchronous.
- Decoupling producer dan consumer.
- Retry dan buffering.

Trade-off:
- Infrastruktur tambahan.
- Eventual consistency.
- Idempotency dan observability.

## Matriks keputusan

Sebelum memilih, jawab:
1. Apakah komunikasi harus sinkron?
2. Seberapa sering fungsi dipanggil?
3. Seberapa besar data yang dikirim?
4. Apakah proses perlu deploy terpisah?
5. Bagaimana rollback dilakukan?
6. Siapa yang mengelola observability?

## Latihan

Pilih satu fungsi aplikasi lama dan bandingkan HTTP, CLI, FFI, serta queue. Pilih satu pola dan tulis alasan teknisnya.
