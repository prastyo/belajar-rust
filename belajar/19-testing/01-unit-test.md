# Unit testing

Unit test menguji bagian kecil dari program, seperti fungsi atau method.

## Test sederhana

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tambah_dua_angka() {
        assert_eq!(tambah(2, 3), 5);
    }
}
```

Atribut `#[cfg(test)]` membuat module test dikompilasi untuk konfigurasi testing. Atribut `#[test]` menandai fungsi sebagai test.

## Assertion

Macro assertion yang umum:
- `assert!(kondisi)`
- `assert_eq!(aktual, harapan)`
- `assert_ne!(aktual, tidak_diharapkan)`

Jika kondisi tidak terpenuhi, test gagal.

## Menjalankan test

```bash
cargo test
```

Menjalankan satu test berdasarkan nama:

```bash
cargo test tambah_dua_angka
```

## Menguji panic

Jika sebuah fungsi memang diharapkan panic untuk kondisi tertentu, test dapat menggunakan `#[should_panic]`. Gunakan dengan hati-hati; untuk error yang merupakan bagian normal dari alur aplikasi, lebih baik mengembalikan Result.

## Test yang mengembalikan Result

```rust
#[test]
fn parsing_angka() -> Result<(), std::num::ParseIntError> {
    let angka: i32 = "42".parse()?;
    assert_eq!(angka, 42);
    Ok(())
}
```

Test dianggap berhasil jika mengembalikan Ok.

## Latihan

Tambahkan unit test untuk fungsi menghitung luas persegi panjang. Uji nilai normal dan nilai batas yang relevan.
