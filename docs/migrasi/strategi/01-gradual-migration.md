# Strategi migrasi bertahap ke Rust

Migrasi aplikasi yang sudah berjalan tidak harus dilakukan dengan menulis ulang seluruh sistem. Pendekatan bertahap mengurangi risiko dan memungkinkan tim membandingkan hasil pada setiap tahap.

## Prinsip utama

1. Pertahankan aplikasi lama tetap berjalan selama transisi.
2. Pilih satu komponen dengan batas tanggung jawab yang jelas.
3. Definisikan kontrak input dan output.
4. Implementasikan komponen baru di Rust.
5. Uji kesesuaian hasil dengan implementasi lama.
6. Alihkan traffic secara bertahap.
7. Siapkan rollback sebelum meningkatkan cakupan.

## Pola strangler

Pola strangler mengganti bagian sistem lama sedikit demi sedikit. Request baru diarahkan ke komponen baru berdasarkan route, fitur, atau aturan tertentu, sementara bagian lain tetap menggunakan aplikasi lama.

Contoh:

```text
Client
  |
  v
Aplikasi lama / gateway
  |                 |
  v                 v
Modul lama       Layanan Rust
```

Mulai dari satu endpoint atau proses batch yang tidak memiliki terlalu banyak ketergantungan.

## Memilih kandidat pertama

Kandidat yang baik:
- Memiliki input dan output yang jelas.
- Tidak terlalu terikat dengan session atau state internal framework lama.
- Memiliki test atau hasil pembanding.
- Menjadi bottleneck yang terukur, atau merupakan komponen mandiri.
- Dapat di-rollback tanpa menghentikan seluruh aplikasi.

Jangan memilih komponen kritis hanya karena ingin membuktikan Rust lebih cepat. Ukur dahulu masalah yang ingin diselesaikan.

## Kontrak antar layanan

Untuk komunikasi lintas bahasa, HTTP/JSON sering menjadi batas yang mudah dipahami. Definisikan:
- Path dan HTTP method.
- Skema request dan response.
- Format tanggal, angka, dan nullability.
- Kode status dan bentuk error.
- Timeout, retry, dan idempotency.
- Autentikasi dan otorisasi.

## Database

Jangan langsung mengubah skema database bersamaan dengan migrasi bahasa jika tidak diperlukan. Pertahankan kontrak database terlebih dahulu, gunakan transaksi dan strategi kompatibilitas, lalu rencanakan perubahan skema secara terpisah.

## Checklist migrasi

- [ ] Baseline performa dan error aplikasi lama tersedia.
- [ ] Kontrak input-output terdokumentasi.
- [ ] Test karakteristik aplikasi lama tersedia.
- [ ] Implementasi Rust memiliki test yang setara.
- [ ] Logging dan monitoring tersedia.
- [ ] Timeout dan batas resource ditentukan.
- [ ] Rollback diuji.
- [ ] Data sensitif tidak masuk log.

## Kesimpulan

Migrasi yang berhasil bukan sekadar memindahkan source code. Migrasi harus mempertahankan perilaku bisnis, keamanan, observability, dan kemampuan rollback.
