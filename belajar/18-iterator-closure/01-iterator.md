# Iterator

Iterator menghasilkan elemen satu per satu. Iterator digunakan luas pada koleksi dan operasi pemrosesan data.

## Membuat iterator

```rust
fn main() {
    let angka = vec![10, 20, 30];

    let mut iter = angka.iter();

    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
    println!("{:?}", iter.next());
}
```

Method `next` mengembalikan `Option`: Some untuk elemen berikutnya dan None ketika iterator habis.

## for dan iterator

```rust
fn main() {
    let angka = vec![1, 2, 3];

    for nilai in angka.iter() {
        println!("{}", nilai);
    }
}
```

Loop `for` menggunakan mekanisme IntoIterator.

## Adapter iterator

Adapter mengubah iterator dan biasanya bersifat lazy, artinya operasi belum dijalankan sampai iterator dikonsumsi.

```rust
fn main() {
    let angka = vec![1, 2, 3, 4, 5, 6];

    let hasil: Vec<i32> = angka
        .iter()
        .filter(|nilai| **nilai % 2 == 0)
        .map(|nilai| nilai * 10)
        .collect();

    println!("{:?}", hasil);
}
```

- `filter` memilih elemen yang memenuhi kondisi.
- `map` mengubah setiap elemen.
- `collect` mengumpulkan hasil ke koleksi.

## sum dan count

```rust
fn main() {
    let angka = [10, 20, 30];

    let total: i32 = angka.iter().sum();
    let jumlah = angka.iter().count();

    println!("Total: {}, jumlah: {}", total, jumlah);
}
```

## iter, iter_mut, dan into_iter

- `iter()`: meminjam elemen secara immutable.
- `iter_mut()`: meminjam elemen secara mutable.
- `into_iter()`: menghasilkan elemen sesuai aturan IntoIterator dan dapat memindahkan ownership.

Perhatikan perbedaan ini saat koleksi masih akan digunakan setelah iterasi.

## Latihan

Dari daftar angka, buat iterator untuk memilih angka genap, mengalikan masing-masing dengan dua, lalu menghitung totalnya.
