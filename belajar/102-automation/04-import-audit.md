# Audit trail untuk proses import

Audit trail merekam apa yang terjadi selama proses import agar hasil dapat ditelusuri dan dipertanggungjawabkan.

## Informasi run

Simpan:
- Import ID.
- Nama sumber atau identitas file.
- Waktu mulai dan selesai.
- Pengguna atau proses pemicu.
- Versi parser.
- Jumlah record.
- Status akhir.

## Detail record

Untuk record yang ditolak, catat nomor baris, key, field, dan alasan. Hindari menyimpan seluruh data sensitif.

## Status proses

Status dapat berupa:
- Queued.
- Running.
- Completed.
- Completed with errors.
- Failed.
- Cancelled.

Tetapkan transisi status yang valid.

## Korelasi

Gunakan import ID pada log, tabel audit, dan laporan error agar seluruh proses dapat ditelusuri.

## Retensi

Tentukan berapa lama audit dan file sumber disimpan. Terapkan kebijakan penghapusan sesuai kebutuhan bisnis dan regulasi.

## Latihan

Buat tabel audit import dan laporan ringkasan untuk proses CSV. Pastikan run yang gagal tetap meninggalkan informasi diagnosis.
