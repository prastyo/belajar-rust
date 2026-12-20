# Pemetaan tipe data SQL Server ke Rust

Saat menghubungkan Rust dengan SQL Server, pemetaan tipe data harus ditentukan secara eksplisit dan diuji pada driver yang digunakan.

## Tipe numerik

| SQL Server | Pertimbangan tipe Rust |
|---|---|
| tinyint | u8 |
| smallint | i16 |
| int | i32 |
| bigint | i64 |
| bit | bool |
| decimal/numeric | Tipe decimal atau representasi integer sesuai presisi |
| float | f64 |
| real | f32 |

Jangan memetakan decimal ke floating point jika ketepatan angka bisnis harus dipertahankan.

## Teks

varchar dan nvarchar memiliki karakteristik encoding berbeda. Pastikan driver menangani Unicode sesuai kebutuhan data.

char dan nchar memiliki panjang tetap, sehingga perhatikan padding ketika membaca nilai.

## Tanggal dan waktu

SQL Server memiliki beberapa tipe tanggal/waktu dengan presisi dan timezone berbeda:
- date.
- time.
- datetime.
- datetime2.
- datetimeoffset.
- smalldatetime.

Tentukan representasi Rust yang sesuai dan jangan menghilangkan offset timezone jika nilainya bermakna.

## Nullability

Kolom nullable perlu dipetakan ke tipe opsional seperti Option<T>. Kolom NOT NULL dapat dipetakan ke tipe nilai langsung setelah driver berhasil membaca data.

## Uji batas

Uji nilai minimum, maksimum, NULL, string Unicode, decimal dengan pecahan, dan timestamp dengan offset.

## Latihan

Buat tabel mapping untuk skema SQL Server yang digunakan aplikasi. Catat tipe Rust, aturan nullability, presisi, dan test konversi.
