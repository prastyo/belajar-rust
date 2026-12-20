# Recovery dan rollback proses import

Import dapat gagal karena file rusak, jaringan terputus, database penuh, atau proses dihentikan. Sistem perlu memiliki strategi pemulihan.

## Staging

Masukkan data ke staging terlebih dahulu. Validasi sebelum memindahkan data ke tabel utama.

## Checkpoint

Simpan posisi batch terakhir yang berhasil. Pastikan checkpoint dan data yang disimpan konsisten.

## Retry

Retry hanya untuk error sementara. Gunakan batas percobaan dan jeda. Jangan retry validation error tanpa perubahan input.

## Rollback

Jika semua record harus atomik, gunakan transaksi sesuai kemampuan database. Untuk import sangat besar, transaksi tunggal mungkin tidak praktis; gunakan batch dan status proses yang jelas.

## File output

Tulis ke file sementara lalu rename setelah selesai. Ini mencegah file setengah jadi dibaca sebagai hasil final.

## Latihan

Rancang proses import 1 juta record yang dapat dilanjutkan setelah kegagalan. Tentukan checkpoint, idempotency, audit, dan strategi rollback.
