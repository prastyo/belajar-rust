# Code review untuk proyek Rust

Code review memastikan perubahan benar secara teknis, mudah dipelihara, dan sesuai tujuan proyek.

## Hal yang diperiksa

### Kebenaran

- Apakah perilaku sesuai requirement?
- Apakah kasus batas sudah ditangani?
- Apakah error dikembalikan dengan benar?
- Apakah operasi database aman dan transaksional?

### Ownership dan borrowing

- Apakah ownership jelas?
- Apakah clone memang diperlukan?
- Apakah lifetime aman?
- Apakah interior mutability digunakan dengan alasan yang tepat?

### API dan desain

- Apakah nama fungsi dan tipe mudah dipahami?
- Apakah visibilitas item terlalu luas?
- Apakah error type sesuai kontrak?
- Apakah abstraksi menambah manfaat nyata?

### Test dan dokumentasi

- Apakah test mencakup kasus normal dan gagal?
- Apakah perubahan API disertai dokumentasi?
- Apakah contoh dokumentasi dapat dijalankan?

## Review yang efektif

Berikan komentar yang spesifik, jelaskan dampaknya, dan usulkan arah perbaikan. Pisahkan temuan bug dari preferensi gaya.

## Latihan

Review satu PR latihan. Buat minimal tiga komentar yang membahas correctness, error handling, dan maintainability.
