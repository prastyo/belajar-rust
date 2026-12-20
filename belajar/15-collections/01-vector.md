# Vector (Vec<T>)

Vector adalah koleksi yang menyimpan banyak elemen dengan tipe yang sama. Berbeda dari array, ukuran Vector dapat bertambah atau berkurang saat program berjalan.

## Membuat Vector

```rust
fn main() {
    let angka: Vec<i32> = Vec::new();
    println!("Panjang: {}", angka.len());

    let nama = vec!["Ani", "Budi", "Citra"];
    println!("{:?}", nama);
}
```

Macro `vec!` memudahkan pembuatan Vector dengan isi awal.

## Menambah elemen

```rust
fn main() {
    let mut stok = Vec::new();

    stok.push(10);
    stok.push(20);
    stok.push(30);

    println!("{:?}", stok);
}
```

Vector harus mutable jika elemennya akan diubah.

## Membaca elemen

Gunakan indexing jika indeks dijamin valid:

```rust
fn main() {
    let angka = vec![10, 20, 30];
    println!("{}", angka[0]);
}
```

Index yang tidak tersedia akan menyebabkan panic. Untuk akses yang lebih aman, gunakan `get`:

```rust
fn main() {
    let angka = vec![10, 20, 30];

    match angka.get(5) {
        Some(nilai) => println!("{}", nilai),
        None => println!("Indeks tidak tersedia"),
    }
}
```

## Iterasi

```rust
fn main() {
    let angka = vec![10, 20, 30];

    for nilai in &angka {
        println!("{}", nilai);
    }

    println!("Jumlah elemen: {}", angka.len());
}
```

Menggunakan `&angka` meminjam elemen sehingga Vector tetap dapat digunakan setelah loop.

## Mengubah elemen melalui mutable reference

```rust
fn main() {
    let mut angka = vec![1, 2, 3];

    for nilai in &mut angka {
        *nilai *= 2;
    }

    println!("{:?}", angka);
}
```

Operator `*` digunakan untuk mengakses nilai melalui mutable reference.

## Latihan

Buat Vector berisi lima angka, tambahkan satu angka, hapus satu elemen, lalu hitung total seluruh elemennya.
