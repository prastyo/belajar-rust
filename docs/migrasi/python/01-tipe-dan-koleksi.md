# Migrasi Python ke Rust: tipe dan koleksi

Python adalah bahasa dengan dynamic typing, sedangkan Rust memeriksa tipe secara statis. Migrasi yang baik dimulai dengan memetakan bentuk data dan kontrak fungsi.

## Variabel

Python:

```python
jumlah = 10
nama = "Tas"
```

Rust:

```rust
fn main() {
    let jumlah: u32 = 10;
    let nama: &str = "Tas";

    println!("{} {}", jumlah, nama);
}
```

Rust dapat menyimpulkan tipe, tetapi anotasi eksplisit sering membantu saat belajar.

## List menjadi Vec

Python:

```python
angka = [10, 20, 30]
angka.append(40)
```

Rust:

```rust
fn main() {
    let mut angka = vec![10, 20, 30];
    angka.push(40);
    println!("{:?}", angka);
}
```

Vector berisi elemen dengan tipe yang sama.

## Dictionary menjadi HashMap

Python:

```python
stok = {"TAS-01": 10, "TAS-02": 25}
```

Rust:

```rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();
    stok.insert("TAS-01", 10);
    stok.insert("TAS-02", 25);
    println!("{:?}", stok.get("TAS-01"));
}
```

## Tuple dan struct

Tuple Rust memiliki panjang dan tipe posisi yang tetap. Untuk data domain seperti produk, pengguna, atau transaksi, struct biasanya lebih jelas daripada tuple.

## Latihan migrasi

Migrasikan dictionary stok dari Python menjadi HashMap Rust. Buat fungsi yang mencari stok dan mengembalikan Option.
