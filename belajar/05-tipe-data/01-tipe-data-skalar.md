# Tipe data skalar

Rust adalah bahasa bertipe statis. Setiap nilai memiliki tipe yang diketahui compiler, baik melalui anotasi maupun type inference.

## Integer

Tipe integer umum:

| Tipe | Ukuran | Rentang |
|---|---:|---|
| `i8` | 8 bit | -128 sampai 127 |
| `i16` | 16 bit | -32.768 sampai 32.767 |
| `i32` | 32 bit | sekitar -2,1 miliar sampai 2,1 miliar |
| `i64` | 64 bit | integer bertanda 64 bit |
| `i128` | 128 bit | integer bertanda 128 bit |
| `u8` | 8 bit | 0 sampai 255 |
| `u16` | 16 bit | 0 sampai 65.535 |
| `u32` | 32 bit | integer tanpa tanda 32 bit |
| `u64` | 64 bit | integer tanpa tanda 64 bit |
| `u128` | 128 bit | integer tanpa tanda 128 bit |
| `isize` / `usize` | mengikuti arsitektur | ukuran pointer |

Integer literal dapat menggunakan underscore agar lebih mudah dibaca:

```rust
fn main() {
    let jumlah: u32 = 1_000_000;
    let suhu: i32 = -5;

    println!("Jumlah: {}", jumlah);
    println!("Suhu: {}", suhu);
}
```

Gunakan tipe yang sesuai dengan rentang data. Jangan menganggap semua integer selalu aman dari overflow.

## Floating point

Rust menyediakan `f32` dan `f64`. Tipe `f64` umum digunakan untuk perhitungan desimal.

```rust
fn main() {
    let tinggi: f64 = 170.5;
    let berat: f64 = 65.2;

    println!("Tinggi: {}, berat: {}", tinggi, berat);
}
```

Floating point memiliki keterbatasan presisi. Untuk uang atau nilai yang membutuhkan ketepatan desimal, pertimbangkan representasi integer dalam satuan terkecil atau tipe desimal dari library yang sesuai.

## Boolean

Tipe `bool` hanya memiliki nilai `true` dan `false`.

```rust
fn main() {
    let aktif: bool = true;
    let selesai: bool = false;

    println!("Aktif: {}", aktif);
    println!("Selesai: {}", selesai);
}
```

## Character

Tipe `char` mewakili satu Unicode scalar value dan ditulis menggunakan tanda kutip tunggal.

```rust
fn main() {
    let huruf: char = 'R';
    let emoji: char = '🦀';

    println!("{} {}", huruf, emoji);
}
```

`char` bukan satu byte. Untuk teks UTF-8, gunakan `String` atau `&str`.

## Latihan

Buat variabel untuk menyimpan jumlah produk, harga dalam rupiah sebagai integer, status aktif, dan satu karakter. Cetak seluruh nilainya.
