# Migrasi Python ke Rust: exception dan iterasi

## Exception menjadi Result

Python:

```python
def parse_jumlah(teks):
    return int(teks)
```

Rust:

```rust
fn parse_jumlah(teks: &str) -> Result<u32, std::num::ParseIntError> {
    teks.parse()
}
```

Rust meminta pemanggil menangani atau meneruskan error secara eksplisit.

## List comprehension menjadi iterator

Python:

```python
angka = [1, 2, 3, 4, 5]
genap = [x * 2 for x in angka if x % 2 == 0]
```

Rust:

```rust
fn main() {
    let angka = [1, 2, 3, 4, 5];

    let genap: Vec<i32> = angka
        .iter()
        .filter(|x| **x % 2 == 0)
        .map(|x| x * 2)
        .collect();

    println!("{:?}", genap);
}
```

Iterator Rust bersifat lazy sampai dikonsumsi, misalnya dengan collect, sum, atau for.

## Generator dan iterator

Python generator menghasilkan nilai secara bertahap. Rust memiliki trait Iterator dan dapat membuat iterator khusus dengan mengimplementasikan next. Untuk stream asynchronous, ekosistem Rust memiliki abstraksi Stream dari crate terkait.

## Tips migrasi

- Identifikasi exception yang merupakan error bisnis dan yang merupakan kegagalan teknis.
- Tentukan tipe error yang jelas.
- Gunakan iterator untuk transformasi data yang berurutan.
- Ukur performa sebelum melakukan optimasi manual.

## Latihan migrasi

Ubah fungsi Python yang memfilter dan mengubah daftar angka menjadi pipeline iterator Rust. Tambahkan test untuk input kosong dan input campuran.
