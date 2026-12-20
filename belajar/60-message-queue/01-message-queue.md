# Message queue dan event-driven architecture

Message queue memisahkan pengirim pekerjaan dari pemrosesnya. Producer mengirim pesan, sedangkan consumer memproses pesan ketika tersedia.

## Kapan menggunakan queue?

- Pekerjaan tidak harus selesai dalam request pengguna.
- Beban perlu diserap sementara.
- Proses dapat dipisahkan ke worker.
- Beberapa consumer perlu memproses event.
- Sistem membutuhkan retry dan dead-letter handling.

## Delivery semantics

- At-most-once: pesan dapat hilang, tetapi tidak diproses berulang.
- At-least-once: pesan dapat diproses lebih dari sekali.
- Exactly-once: jaminan end-to-end sulit dicapai dan biasanya memerlukan desain khusus.

Pada banyak sistem, consumer harus idempotent karena pesan dapat diterima ulang.

## Dead-letter queue

Pesan yang terus gagal dapat dipindahkan ke dead-letter queue agar tidak menghambat antrean utama dan dapat diperiksa.

## Event vs command

- Command meminta suatu tindakan dilakukan.
- Event menyatakan sesuatu telah terjadi.

Nama dan kontrak pesan perlu stabil agar producer dan consumer dapat dikembangkan secara terpisah.

## Latihan

Rancang queue untuk proses pembuatan laporan. Tentukan format pesan, retry, idempotency key, dead-letter handling, dan cara memantau antrean.
