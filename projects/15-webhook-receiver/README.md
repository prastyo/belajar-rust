# Proyek 15: Webhook receiver

Webhook receiver menerima event dari layanan eksternal melalui HTTP POST.

## Tujuan

Membangun endpoint yang menerima event JSON, memvalidasi signature, menyimpan event, dan memprosesnya secara asynchronous.

## Alur

1. Terima request.
2. Batasi ukuran body.
3. Verifikasi signature menggunakan secret dan algoritma sesuai provider.
4. Validasi timestamp untuk mengurangi risiko replay.
5. Periksa event ID agar tidak diproses dua kali.
6. Simpan event ke durable storage.
7. Kembalikan response sukses setelah event diterima dengan aman.
8. Proses event melalui worker.

## Idempotency

Provider dapat mengirim ulang webhook jika tidak menerima response. Gunakan event ID atau idempotency key untuk mencegah efek ganda.

## Keamanan

- Jangan mempercayai payload sebelum signature diverifikasi.
- Jangan log secret.
- Batasi ukuran request.
- Terapkan rate limit.
- Gunakan HTTPS.
- Validasi event type dan schema.

## Latihan

Buat Axum endpoint yang menerima event produk. Simpan event ke queue in-memory untuk latihan, lalu tambahkan deduplication berdasarkan event ID.

## Kriteria selesai

Test mencakup signature invalid, event duplikat, payload invalid, dan request valid.
