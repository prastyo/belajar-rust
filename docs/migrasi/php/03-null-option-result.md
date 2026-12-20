# Migrasi PHP ke Rust: null, Option, dan Result

PHP memiliki nilai null dan mekanisme exception. Rust memisahkan dua situasi yang sering tercampur: nilai yang mungkin tidak ada dan operasi yang mungkin gagal.

## Nilai yang mungkin tidak ada: Option

PHP:

```php
$nama = $data['nama'] ?? null;
```

Rust menggunakan Option:

```rust
fn cari_nama(kode: &str) -> Option<String> {
    if kode == "USR-01" {
        Some(String::from("Budi"))
    } else {
        None
    }
}

fn main() {
    match cari_nama("USR-01") {
        Some(nama) => println!("{}", nama),
        None => println!("Nama tidak ditemukan"),
    }
}
```

Option memaksa pemanggil mempertimbangkan kemungkinan tidak adanya nilai.

## Operasi yang gagal: Result

PHP dapat menggunakan exception atau memeriksa return value. Rust menggunakan Result untuk operasi yang dapat berhasil atau gagal.

```rust
fn parse_jumlah(teks: &str) -> Result<u32, std::num::ParseIntError> {
    teks.parse::<u32>()
}

fn main() {
    match parse_jumlah("125") {
        Ok(jumlah) => println!("Jumlah: {}", jumlah),
        Err(error) => eprintln!("Input tidak valid: {}", error),
    }
}
```

## Perbedaan konsep

| Kebutuhan | Rust |
|---|---|
| Data mungkin tidak ada | Option<T> |
| Operasi mungkin gagal | Result<T, E> |
| Kegagalan yang tidak dapat dipulihkan | panic, gunakan terbatas |

Jangan menggunakan panic untuk menggantikan setiap exception PHP. Error input, database, file, dan jaringan biasanya merupakan bagian dari alur normal yang perlu ditangani.

## Latihan migrasi

Buat fungsi pencarian produk yang mengembalikan Option dan fungsi parsing jumlah yang mengembalikan Result. Tangani kedua hasil tersebut pada pemanggil.
