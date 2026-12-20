# Background worker dan scheduled job

Tidak semua pekerjaan harus dijalankan dalam request HTTP. Proses yang lama atau terjadwal dapat dipindahkan ke worker.

## Jenis pekerjaan

- Scheduled job: berjalan pada jadwal tertentu.
- Background job: diproses di luar request utama.
- Queue consumer: mengambil pekerjaan dari antrean.
- Batch processing: memproses data dalam kelompok.

## Pisahkan proses dari pemicu

Rancang fungsi bisnis yang dapat dipanggil dari HTTP handler, CLI, maupun worker. Dengan demikian logika tidak terikat pada satu cara pemanggilan.

## Idempotency

Scheduled job dapat berjalan ulang karena retry, restart, atau kesalahan scheduler. Pastikan operasi tidak menggandakan efek jika dijalankan lebih dari sekali.

## Lock pekerjaan

Jika beberapa instance aplikasi berjalan, cegah job yang sama dieksekusi bersamaan jika prosesnya tidak aman untuk paralel. Gunakan mekanisme lock terdistribusi atau penanda status yang atomik.

## Observability

Catat waktu mulai, waktu selesai, jumlah data diproses, error, dan identitas eksekusi. Jangan hanya mencatat pesan "job selesai".

## Shutdown

Worker perlu menangani shutdown dengan tertib: hentikan penerimaan job baru, selesaikan atau batalkan pekerjaan berjalan sesuai kebijakan, lalu lepaskan resource.

## Latihan

Rancang job harian untuk membuat ringkasan stok. Tentukan jadwal, mekanisme lock, retry, idempotency, dan cara memantau hasilnya.
