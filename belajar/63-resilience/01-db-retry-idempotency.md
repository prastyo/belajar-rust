# Timeout, retry, dan idempotency pada database

Kegagalan jaringan dapat terjadi ketika aplikasi mengirim query atau transaksi. Aplikasi perlu membedakan operasi yang aman diulang dan operasi yang dapat menghasilkan efek ganda.

## Timeout

Tetapkan timeout untuk memperoleh koneksi, menjalankan query, dan menunggu transaksi. Timeout harus sesuai dengan SLA dan karakteristik query.

## Retry

Retry hanya untuk error sementara yang memang dapat pulih. Jangan retry semua error secara membabi buta.

Contoh error yang perlu dianalisis:
- Koneksi terputus.
- Deadlock.
- Timeout.
- Constraint violation.
- Query syntax error.

Kesalahan sintaks atau pelanggaran constraint biasanya tidak akan selesai hanya dengan mengulang query.

## Idempotency

Operasi idempotent menghasilkan keadaan akhir yang sama ketika dijalankan lebih dari sekali dengan input dan konteks yang sama.

Untuk request transaksi, gunakan idempotency key atau constraint unik yang dirancang dengan benar agar retry tidak menggandakan perubahan.

## Transaksi dan hasil tidak pasti

Jika koneksi terputus saat commit, client mungkin tidak tahu apakah transaksi berhasil. Jangan langsung mengulang tanpa memeriksa status atau menggunakan mekanisme idempotency.

## Latihan

Rancang endpoint pembuatan transaksi yang dapat di-retry oleh client. Tentukan idempotency key, masa simpan key, dan cara mengembalikan hasil request yang pernah diproses.
