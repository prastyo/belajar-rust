# Closures

Closure adalah fungsi anonim yang dapat menangkap nilai dari lingkungan tempat closure dibuat.

## Closure sederhana

```rust
fn main() {
    let tambah = |a: i32, b: i32| a + b;

    println!("{}", tambah(10, 20));
}
```

Closure dapat disimpan ke variabel dan dipanggil seperti fungsi.

## Type inference

Compiler dapat menyimpulkan tipe parameter closure dari konteks penggunaan. Pada contoh awal, tipe dapat ditulis eksplisit agar lebih mudah dibaca.

## Menangkap variabel dari lingkungan

```rust
fn main() {
    let faktor = 3;
    let kali = |nilai| nilai * faktor;

    println!("{}", kali(10));
}
```

Closure menangkap `faktor` dari scope luar.

## move closure

Kata kunci `move` memaksa closure mengambil ownership nilai yang ditangkap:

```rust
fn main() {
    let nama = String::from("Rust");

    let cetak = move || println!("{}", nama);
    cetak();
}
```

Hal ini berguna antara lain ketika closure perlu memiliki data sendiri, misalnya saat dikirim ke thread.

## Closure pada iterator

```rust
fn main() {
    let angka = vec![1, 2, 3, 4];

    let kuadrat: Vec<i32> = angka.iter().map(|n| n * n).collect();

    println!("{:?}", kuadrat);
}
```

## Latihan

Buat closure untuk menghitung diskon dari harga dan persentase. Gunakan closure tersebut pada beberapa nilai harga.
