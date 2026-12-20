# Signal handling dan shutdown proses

Signal adalah mekanisme sistem operasi untuk memberi tahu proses tentang suatu kejadian, seperti permintaan terminasi.

## Signal umum

Pada sistem Unix-like, SIGINT sering dikirim ketika pengguna menekan Ctrl+C. SIGTERM biasanya digunakan untuk meminta proses berhenti secara terkontrol.

Perilaku dan ketersediaan signal berbeda antar platform.

## Shutdown terkontrol

Saat menerima permintaan shutdown:
1. Hentikan penerimaan pekerjaan baru.
2. Selesaikan pekerjaan yang aman untuk diselesaikan.
3. Tutup koneksi dan file.
4. Simpan state yang perlu dipertahankan.
5. Keluar dengan status yang sesuai.

## Library

Standard library tidak menyediakan abstraksi signal lintas platform yang lengkap. Crate seperti tokio dan ctrlc dapat membantu sesuai kebutuhan dan target.

## Hindari operasi berat pada signal handler

Signal handler memiliki batasan khusus pada beberapa platform. Gunakan mekanisme yang aman untuk memberi sinyal ke loop utama, bukan menjalankan logika aplikasi kompleks langsung di handler.

## Latihan

Buat worker yang menerima Ctrl+C, berhenti menerima pekerjaan baru, lalu menyelesaikan pekerjaan yang sedang berjalan sebelum keluar.
