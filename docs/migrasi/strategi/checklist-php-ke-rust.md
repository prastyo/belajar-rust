# Checklist teknis migrasi aplikasi PHP ke Rust

Dokumen ini membantu tim merencanakan migrasi modul PHP ke Rust secara bertahap.

## Tahap 1 — Pemetaan modul

- [ ] Catat fungsi bisnis modul.
- [ ] Identifikasi route, controller, model, dan library yang dipakai.
- [ ] Catat tabel, view, stored procedure, dan query yang digunakan.
- [ ] Identifikasi session, permission, autentikasi, dan otorisasi.
- [ ] Catat proses batch, cron, dan integrasi eksternal.
- [ ] Ukur volume data, pola akses, latency, dan error.

## Tahap 2 — Definisikan kontrak

- [ ] Tetapkan request dan response.
- [ ] Tetapkan format tanggal, waktu, angka, dan timezone.
- [ ] Tetapkan aturan nullability.
- [ ] Tetapkan format error dan status HTTP.
- [ ] Tetapkan validasi dan aturan bisnis.
- [ ] Tetapkan autentikasi dan otorisasi.
- [ ] Tetapkan timeout, retry, dan batas payload.

## Tahap 3 — Implementasi Rust

- [ ] Buat crate dan struktur module.
- [ ] Definisikan struct untuk model domain.
- [ ] Gunakan Option untuk nilai opsional.
- [ ] Gunakan Result untuk kegagalan yang dapat dipulihkan.
- [ ] Rancang ownership dan borrowing sebelum menambah clone.
- [ ] Tambahkan unit test dan integration test.
- [ ] Tambahkan logging dan correlation ID.

## Tahap 4 — Integrasi database

- [ ] Pertahankan kontrak skema awal jika memungkinkan.
- [ ] Gunakan parameter binding.
- [ ] Tentukan batas transaksi.
- [ ] Tentukan connection pooling.
- [ ] Uji kompatibilitas tipe data.
- [ ] Uji rollback dan kegagalan koneksi.
- [ ] Hindari dual write tanpa mekanisme konsistensi.

## Tahap 5 — Cutover

- [ ] Uji pada lingkungan test.
- [ ] Bandingkan hasil dengan implementasi PHP.
- [ ] Uji beban yang representatif.
- [ ] Aktifkan pada cakupan pengguna kecil.
- [ ] Pantau error rate, latency, dan resource.
- [ ] Siapkan dan uji rollback.
- [ ] Perluas traffic setelah hasil stabil.

## Tahap 6 — Setelah migrasi

- [ ] Hapus kode lama hanya setelah tidak lagi digunakan.
- [ ] Perbarui dokumentasi dan runbook.
- [ ] Pastikan monitoring dan alert tersedia.
- [ ] Review biaya operasional.
- [ ] Dokumentasikan pelajaran migrasi.

## Prinsip keputusan

Migrasikan modul karena ada alasan teknis atau bisnis yang terukur, bukan semata-mata karena Rust adalah bahasa baru. Jika modul lama stabil dan tidak menjadi masalah, mempertahankannya bisa menjadi keputusan paling tepat.
