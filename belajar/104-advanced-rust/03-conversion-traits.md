# From, Into, TryFrom, dan TryInto

Trait konversi membuat perpindahan antar tipe lebih eksplisit dan dapat digunakan ulang.

## From dan Into

From<T> mendefinisikan konversi infallible dari T ke tipe tujuan. Implementasi From secara otomatis menyediakan Into yang sesuai.

    let teks = String::from("Rust");

## TryFrom dan TryInto

Untuk konversi yang dapat gagal, gunakan TryFrom dan TryInto.

    let angka: Result<u8, _> = u8::try_from(300_u16);

Hasil Err muncul karena 300 tidak dapat direpresentasikan oleh u8.

## Konversi domain

Kamu dapat mengimplementasikan From untuk mengubah DTO menjadi domain model jika konversi selalu valid. Jika perlu validasi, gunakan TryFrom atau fungsi constructor yang mengembalikan Result.

## Hindari konversi tersembunyi

Konversi harus jelas dan tidak boleh membuang informasi secara diam-diam.

## Latihan

Buat tipe JumlahStok dan implementasikan TryFrom<i64> yang menolak nilai negatif atau nilai di luar rentang.
