# Runbook operasi aplikasi Rust

Runbook membantu operator menjalankan, memantau, dan memulihkan aplikasi.

## Informasi layanan

Dokumentasikan:
- Nama service.
- Owner.
- Environment.
- Port.
- Dependency.
- Lokasi konfigurasi.
- Dashboard monitoring.
- Kontak eskalasi.

## Prosedur startup

1. Validasi konfigurasi.
2. Pastikan dependency tersedia.
3. Jalankan migrasi yang disetujui.
4. Start service.
5. Periksa readiness.
6. Pastikan metrics dan log masuk.

## Prosedur shutdown

1. Hentikan traffic baru.
2. Tunggu request aktif.
3. Hentikan worker.
4. Tutup koneksi.
5. Verifikasi proses berhenti.

## Diagnosis masalah

Periksa:
- Error rate.
- Latency p95 dan p99.
- Koneksi database.
- Queue backlog.
- CPU dan memori.
- Disk.
- Perubahan deployment terakhir.

## Rollback

Tuliskan versi artifact yang diketahui baik, langkah rollback, dampak migrasi database, dan cara memverifikasi pemulihan.

## Insiden

Catat waktu, dampak, tindakan, keputusan, dan hasil. Setelah insiden, buat tindak lanjut yang memiliki owner dan tenggat.
