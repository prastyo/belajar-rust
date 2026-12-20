# Capstone: Sistem inventaris Rust end-to-end

Capstone ini menggabungkan materi dasar sampai backend menjadi satu proyek yang dapat dikembangkan bertahap.

## Tujuan

Membangun layanan inventaris dengan domain produk, lokasi, saldo, dan mutasi stok.

## Modul

- domain: model dan aturan bisnis.
- application: use case.
- infrastructure: database dan repository.
- api: REST endpoint.
- cli: administrasi dan import.
- tests: unit, integration, dan contract test.

## Fitur minimum

1. CRUD master produk.
2. CRUD lokasi.
3. Penerimaan stok.
4. Pengeluaran stok.
5. Transfer antar lokasi.
6. Riwayat mutasi.
7. Import CSV.
8. Laporan saldo.
9. Autentikasi dan permission.
10. Audit trail.

## Aturan bisnis

- Stok tidak boleh negatif.
- Setiap mutasi memiliki referensi.
- Perubahan saldo dan mutasi harus konsisten.
- Request perubahan harus idempotent.
- Semua operasi sensitif memiliki audit.

## Tahapan pengerjaan

### Tahap 1 — Domain

Buat struct, enum, newtype, dan fungsi bisnis. Tambahkan unit test.

### Tahap 2 — Storage

Mulai dengan storage in-memory, lalu implementasikan database. Uji transaksi dan repository.

### Tahap 3 — API

Buat REST API, validasi request, error response, dan autentikasi.

### Tahap 4 — Import

Buat CSV importer dengan dry-run, staging, checkpoint, dan rekonsiliasi.

### Tahap 5 — Production

Tambahkan logging, metrics, timeout, graceful shutdown, Docker, dan CI.

## Kriteria selesai

- Seluruh test lulus.
- API terdokumentasi.
- Tidak ada query yang menggabungkan input mentah.
- Error ditangani dengan Result.
- Migrasi database terdokumentasi.
- Deployment dan rollback dapat diikuti.
- README menjelaskan cara menjalankan seluruh komponen.
