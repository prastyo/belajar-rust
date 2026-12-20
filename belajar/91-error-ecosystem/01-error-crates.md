# Memilih library error handling

Rust menyediakan Result dan trait Error pada standard library. Ekosistem memiliki crate yang membantu mengelola error pada aplikasi dan library.

## thiserror

thiserror membantu mendefinisikan tipe error khusus dengan implementasi trait Error dan Display yang dihasilkan melalui derive.

Cocok untuk library atau domain yang membutuhkan error type eksplisit.

## anyhow

anyhow membantu aplikasi menggabungkan berbagai error dan menambahkan konteks. Cocok untuk banyak binary application yang tidak perlu mengekspos error type stabil sebagai API publik.

## Jangan mencampur tanpa alasan

Pilih berdasarkan kebutuhan:
- Library publik: error type yang jelas dan stabil.
- Aplikasi: error dengan konteks yang mudah dilacak.
- Domain: enum error yang mewakili kegagalan bisnis.

## Error context

Tambahkan informasi operasi dan resource yang gagal. Jangan memasukkan credential atau data sensitif ke pesan error.

## Latihan

Buat library kecil dengan enum error menggunakan thiserror, lalu buat binary yang menggunakan library tersebut dan menambahkan konteks error pada level aplikasi.
