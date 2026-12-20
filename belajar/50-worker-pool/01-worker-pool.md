# Worker pool

Worker pool menjalankan sejumlah worker tetap untuk memproses antrean pekerjaan. Pola ini mencegah aplikasi membuat thread baru tanpa batas ketika menerima banyak tugas.

## Konsep

- Producer mengirim pekerjaan.
- Queue menyimpan pekerjaan yang menunggu.
- Worker mengambil pekerjaan dari queue.
- Hasil atau error dikirim kembali.
- Shutdown menghentikan worker dengan tertib.

## Mengapa membatasi concurrency?

Membuat terlalu banyak thread dapat meningkatkan penggunaan memori dan context switching. Batasi jumlah worker sesuai CPU, I/O, dan kapasitas layanan yang dipanggil.

## Channel dan thread

Rust menyediakan mpsc channel untuk komunikasi antar thread. Untuk worker pool yang lebih kompleks, perlu dipikirkan:
- Apakah queue bounded atau unbounded.
- Apa yang terjadi ketika queue penuh.
- Bagaimana error worker dilaporkan.
- Bagaimana menghentikan worker.
- Apakah pekerjaan boleh dibatalkan.

## Backpressure

Backpressure membatasi laju producer ketika consumer tidak mampu memproses pekerjaan secepat data masuk. Tanpa backpressure, antrean dapat tumbuh dan menghabiskan memori.

## Latihan

Rancang worker pool untuk memproses daftar file. Tetapkan jumlah worker maksimum, kebijakan error, dan mekanisme shutdown.
