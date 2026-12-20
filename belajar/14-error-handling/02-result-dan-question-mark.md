# Result dan operator ?

`Result<T, E>` digunakan untuk operasi yang dapat berhasil atau gagal.

## Bentuk Result

Secara konseptual:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

## Menangani Result dengan match

```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("Pembagi tidak boleh nol"));
    }

    Ok(a / b)
}

fn main() {
    match bagi(10, 2) {
        Ok(hasil) => println!("Hasil: {}", hasil),
        Err(pesan) => println!("Gagal: {}", pesan),
    }
}
```

## Operator ?

Operator `?` mempermudah propagasi error. Jika hasil Ok, nilainya dikeluarkan. Jika Err, error dikembalikan dari fungsi pemanggil.

```rust
use std::fs;

fn baca_file() -> Result<String, std::io::Error> {
    let isi = fs::read_to_string("data.txt")?;
    Ok(isi)
}

fn main() {
    match baca_file() {
        Ok(isi) => println!("{}", isi),
        Err(error) => eprintln!("Gagal membaca file: {}", error),
    }
}
```

Fungsi yang menggunakan `?` harus memiliki tipe return yang mendukung propagasi error tersebut.

## Menggunakan expect

`expect` mirip unwrap tetapi memungkinkan pesan panic yang lebih jelas. Keduanya tetap menghentikan alur normal jika terjadi kegagalan.

```rust
fn main() {
    let angka: u32 = "123".parse().expect("Input harus berupa angka");
    println!("{}", angka);
}
```

Untuk program yang menerima input tidak tepercaya, lebih baik tangani Result daripada panic.

## Latihan

Buat fungsi untuk mengubah teks menjadi integer menggunakan `parse`. Kembalikan Result, lalu tampilkan hasil sukses atau pesan error di main.
