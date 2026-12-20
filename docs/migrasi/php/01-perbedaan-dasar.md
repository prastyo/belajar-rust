# Migrasi PHP ke Rust: perbedaan dasar

Materi ini ditujukan untuk programmer PHP yang ingin mulai menulis Rust. Tujuannya bukan mengubah sintaks PHP baris demi baris, tetapi memahami perbedaan model bahasa.

## Dynamic typing dan static typing

PHP memungkinkan variabel menyimpan nilai dengan tipe berbeda selama program berjalan:

```php
$nilai = 10;
$nilai = "sepuluh";
```

Rust memeriksa tipe saat kompilasi:

```rust
fn main() {
    let nilai: i32 = 10;
    // nilai = "sepuluh"; // tidak valid
    println!("{}", nilai);
}
```

Di Rust, tipe binding tidak berubah hanya karena nilai baru diberikan. Jika perlu mengubah representasi, buat binding baru atau lakukan konversi yang sesuai.

## Variabel dan mutability

PHP umumnya mengizinkan assignment ulang:

```php
$jumlah = 10;
$jumlah = 20;
```

Rust membuat binding immutable secara default:

```rust
fn main() {
    let mut jumlah = 10;
    jumlah = 20;

    println!("{}", jumlah);
}
```

Gunakan `mut` secara eksplisit ketika nilai memang perlu berubah.

## Fungsi

PHP:

```php
function tambah($a, $b) {
    return $a + $b;
}
```

Rust:

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", tambah(10, 20));
}
```

Parameter dan return type ditulis secara eksplisit. Expression terakhir tanpa titik koma menjadi nilai return.

## Array PHP dan koleksi Rust

Array PHP dapat berfungsi sebagai list maupun associative array. Rust memisahkan kebutuhan tersebut:
- `Vec<T>` untuk daftar elemen sejenis yang ukurannya dapat berubah.
- `[T; N]` untuk array dengan panjang tetap.
- `HashMap<K, V>` untuk pasangan key-value.

Pemisahan ini membuat tipe data dan perilaku koleksi lebih eksplisit.

## Latihan migrasi

Ubah fungsi PHP yang menghitung subtotal menjadi fungsi Rust dengan parameter bertipe integer. Tambahkan test untuk beberapa kombinasi harga dan jumlah.
