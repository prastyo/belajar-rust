# Error handling dan logging production

Error handling production perlu membantu operator menemukan masalah tanpa membocorkan detail internal kepada pengguna.

## Kategori error

- Validation error: input tidak memenuhi aturan.
- Not found: resource tidak ditemukan.
- Conflict: operasi bertentangan dengan kondisi data.
- Dependency error: database atau layanan lain gagal.
- Internal error: kondisi tak terduga pada aplikasi.

## Error internal vs response client

Client membutuhkan pesan yang aman dan stabil. Log internal dapat menyimpan detail teknis yang diperlukan untuk diagnosis, dengan kontrol akses dan redaksi data sensitif.

## Context

Tambahkan konteks pada error seperti operasi, resource, dan correlation ID. Jangan menambahkan password, token, atau data rahasia.

## Retryability

Tandai secara konseptual apakah error dapat dicoba ulang. Validation error dan constraint violation umumnya tidak dapat diselesaikan dengan retry. Gangguan jaringan sementara mungkin dapat dicoba ulang dengan batas.

## Alert

Alert sebaiknya didasarkan pada gejala yang berdampak, misalnya error rate tinggi, latency meningkat, atau job penting gagal. Hindari alert untuk setiap error kecil yang tidak membutuhkan tindakan.

## Latihan

Buat tabel pemetaan domain error ke HTTP status, pesan client, level log, dan kebijakan retry.
