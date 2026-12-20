# Studi kasus: memigrasikan modul CodeIgniter 3 ke Rust

Dokumen ini menggunakan aplikasi PHP CodeIgniter 3 sebagai contoh. Tujuannya memisahkan proses yang cocok dipindahkan ke Rust tanpa mengganggu aplikasi utama.

## Kondisi awal

Aplikasi CI3 dapat tetap menangani:
- Login dan session.
- Tampilan web dan routing yang sudah berjalan.
- Permission pengguna.
- Workflow bisnis yang belum perlu diubah.

Komponen Rust dapat menangani proses terpisah seperti import file besar, pemrosesan data, atau API khusus yang memiliki batas input-output jelas.

## Tahap 1 — Pilih proses

Pilih proses yang:
- Dapat dijalankan tanpa session PHP.
- Memiliki input dan output terukur.
- Dapat diuji secara independen.
- Memiliki bottleneck yang sudah diukur.
- Bisa dikembalikan ke implementasi lama.

## Tahap 2 — Definisikan kontrak

Misalnya CI3 mengirim request ke service Rust untuk memvalidasi batch data.

Tentukan:
- Skema JSON.
- Maksimum jumlah record.
- Format angka dan tanggal.
- Response sukses dan error.
- Timeout.
- Idempotency key.
- Autentikasi antar service.

## Tahap 3 — Jalankan berdampingan

Deploy service Rust sebagai proses terpisah. CI3 memanggilnya melalui HTTP internal. Jangan langsung mengganti semua controller atau model.

## Tahap 4 — Bandingkan hasil

Untuk data yang aman, jalankan proses pembanding di lingkungan test atau staging. Bandingkan:
- Jumlah record.
- Hasil transformasi.
- Total kuantitas.
- Error validasi.
- Durasi proses.
- Penggunaan memori.

Jangan melakukan dual write ke tabel production tanpa desain konsistensi.

## Tahap 5 — Cutover

Alihkan satu proses secara bertahap. Pantau error, latency, dan hasil bisnis. Siapkan feature toggle atau route fallback untuk rollback.

## Integrasi SQL Server

Jika service Rust perlu mengakses SQL Server, verifikasi driver ODBC, autentikasi, TLS, tipe data, transaksi, dan kompatibilitas query dengan versi SQL Server target.

## Kesimpulan

Migrasi yang baik mempertahankan kontrak bisnis terlebih dahulu. Ganti implementasi satu komponen pada satu waktu, bukan mengganti seluruh stack sekaligus.
