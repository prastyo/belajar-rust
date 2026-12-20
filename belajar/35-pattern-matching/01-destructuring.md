# Destructuring dan pattern matching

Pattern matching dapat membongkar nilai menjadi bagian-bagian yang lebih kecil.

## Tuple

```rust
fn main() {
    let data = ("Budi", 30, true);
    let (nama, umur, aktif) = data;

    println!("{} {} {}", nama, umur, aktif);
}
```

## Struct

```rust
struct Produk {
    kode: String,
    stok: u32,
}

fn main() {
    let produk = Produk {
        kode: String::from("TAS-01"),
        stok: 20,
    };

    let Produk { kode, stok } = produk;
    println!("{} {}", kode, stok);
}
```

Destructuring memindahkan field jika field tersebut bukan Copy. Gunakan reference atau pola ref sesuai kebutuhan agar ownership tetap terjaga.

## Enum

```rust
enum Pesan {
    Teks(String),
    Koordinat { x: i32, y: i32 },
    Kosong,
}

fn main() {
    let pesan = Pesan::Koordinat { x: 10, y: 20 };

    match pesan {
        Pesan::Teks(teks) => println!("{}", teks),
        Pesan::Koordinat { x, y } => println!("{}, {}", x, y),
        Pesan::Kosong => println!("Kosong"),
    }
}
```

## Mengabaikan bagian

Gunakan underscore untuk bagian yang tidak diperlukan:

```rust
let (_, umur, _) = ("Budi", 30, true);
println!("{}", umur);
```

## Latihan

Buat enum hasil operasi dengan beberapa varian. Gunakan match untuk mengambil hanya field yang diperlukan.
