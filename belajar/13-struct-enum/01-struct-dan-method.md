# Struct dan method

Struct digunakan untuk mengelompokkan beberapa nilai menjadi satu tipe data yang memiliki makna.

## Struct bernama

```rust
struct Produk {
    nama: String,
    harga: u64,
    stok: u32,
}

fn main() {
    let produk = Produk {
        nama: String::from("Tas"),
        harga: 150_000,
        stok: 25,
    };

    println!("Produk: {}", produk.nama);
    println!("Harga: {}", produk.harga);
    println!("Stok: {}", produk.stok);
}
```

Setiap field memiliki nama dan tipe data.

## Mutable struct

Jika field perlu diubah, binding struct dibuat mutable:

```rust
struct Produk {
    nama: String,
    stok: u32,
}

fn main() {
    let mut produk = Produk {
        nama: String::from("Tas"),
        stok: 10,
    };

    produk.stok -= 1;
    println!("Stok: {}", produk.stok);
}
```

## Tuple struct

Tuple struct memiliki field berdasarkan posisi:

```rust
struct Koordinat(i32, i32);

fn main() {
    let titik = Koordinat(10, 20);
    println!("{}, {}", titik.0, titik.1);
}
```

## Method dengan impl

Method didefinisikan di dalam blok `impl`:

```rust
struct PersegiPanjang {
    panjang: u32,
    lebar: u32,
}

impl PersegiPanjang {
    fn luas(&self) -> u32 {
        self.panjang * self.lebar
    }
}

fn main() {
    let bidang = PersegiPanjang {
        panjang: 10,
        lebar: 5,
    };

    println!("Luas: {}", bidang.luas());
}
```

Parameter `&self` adalah shorthand untuk meminjam instance secara immutable. Method juga dapat menggunakan `&mut self` atau `self` sesuai kebutuhan.

## Associated function

Fungsi di dalam `impl` yang tidak menerima `self` dapat dipanggil menggunakan nama tipe:

```rust
impl PersegiPanjang {
    fn persegi(sisi: u32) -> Self {
        Self {
            panjang: sisi,
            lebar: sisi,
        }
    }
}
```

## Latihan

Buat struct Produk dengan method untuk menghitung nilai persediaan (harga dikali stok) dan method untuk mengurangi stok satu unit.
