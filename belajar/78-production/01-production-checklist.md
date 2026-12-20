# Checklist kesiapan production Rust

Sebelum aplikasi Rust dipasang di production, periksa aspek berikut.

## Build dan release

- [ ] Build release berhasil.
- [ ] Toolchain dan dependency tercatat.
- [ ] Binary diuji pada lingkungan target.
- [ ] Ukuran artifact dan kebutuhan library sistem diketahui.

## Keamanan

- [ ] Input divalidasi.
- [ ] Query database menggunakan parameter binding.
- [ ] Secret disimpan di secret manager.
- [ ] Dependency diperiksa.
- [ ] Endpoint memiliki autentikasi dan otorisasi.
- [ ] Payload dan request rate dibatasi.

## Reliability

- [ ] Timeout tersedia.
- [ ] Retry memiliki batas dan hanya untuk operasi yang aman.
- [ ] Transaksi memiliki batas yang jelas.
- [ ] Shutdown dilakukan secara graceful.
- [ ] Ada prosedur rollback.
- [ ] Worker dapat dipulihkan setelah restart.

## Observability

- [ ] Log terstruktur tersedia.
- [ ] Metrics penting dikumpulkan.
- [ ] Health check dibedakan antara liveness dan readiness.
- [ ] Correlation ID tersedia untuk request lintas layanan.
- [ ] Alert memiliki pemilik dan tindakan yang jelas.

## Database dan data

- [ ] Backup dan restore diuji.
- [ ] Migrasi skema diuji.
- [ ] Query penting memiliki index yang sesuai.
- [ ] Konsistensi data dan idempotency dipahami.
- [ ] Retensi data ditentukan.

## Operasional

- [ ] Konfigurasi environment tervalidasi.
- [ ] Batas CPU, memori, dan koneksi ditetapkan.
- [ ] Runbook tersedia.
- [ ] Tim memahami cara deploy dan rollback.

## Kesimpulan

Production readiness adalah proses berkelanjutan. Checklist perlu disesuaikan dengan risiko, arsitektur, dan SLA aplikasi.
