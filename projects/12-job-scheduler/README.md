# Proyek 12: Scheduler job sederhana

Contoh proses yang memeriksa waktu lokal dan menjalankan job pada awal jam.

## Menjalankan

    cargo run

Hentikan dengan Ctrl+C.

## Batasan contoh

Contoh ini hanya untuk mempelajari waktu dan loop scheduler. Jika proses mati saat jadwal, job dapat terlewat. Jika aplikasi berjalan pada beberapa instance, job dapat berjalan ganda.

## Pengembangan production

Gunakan scheduler yang memiliki persistence atau external job queue, lock terdistribusi, idempotency, retry, audit, dan observability.
