# Migrasi PHP ke Rust: array, list, dan associative array

PHP menggunakan satu tipe array untuk berbagai kebutuhan. Di Rust, pilih struktur data berdasarkan bentuk data dan operasi yang dibutuhkan.

## PHP list menjadi Vec

PHP:

```php
$angka = [10, 20, 30];
$angka[] = 40;
```

Rust:

```rust
fn main() {
    let mut angka = vec![10, 20, 30];
    angka.push(40);

    println!("{:?}", angka);
}
```

Vector menyimpan elemen dengan tipe yang sama.

## PHP associative array menjadi HashMap

PHP:

```php
$stok = [
    "TAS-01" => 10,
    "TAS-02" => 25,
];
```

Rust:

```rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();
    stok.insert(String::from("TAS-01"), 10_u32);
    stok.insert(String::from("TAS-02"), 25_u32);

    println!("{:?}", stok.get("TAS-01"));
}
```

Hasil `get` adalah Option karena key mungkin tidak ada.

## Data dengan struktur tetap menjadi struct

Jika data selalu memiliki field bernama dan tipe yang jelas, gunakan struct daripada HashMap:

```rust
struct Produk {
    kode: String,
    nama: String,
    stok: u32,
}
```

Struct membantu compiler memeriksa field dan tipe data.

## Perhatikan perbedaan null dan key yang tidak ada

Di PHP, akses array yang tidak tersedia dapat menghasilkan warning dan nilai null. Di Rust, `HashMap::get` mengembalikan Option. Program harus menentukan apa yang dilakukan ketika key tidak ditemukan.

## Latihan migrasi

Migrasikan associative array produk menjadi HashMap, lalu ubah representasi satu produk menjadi struct. Jelaskan kapan masing-masing struktur lebih tepat.
