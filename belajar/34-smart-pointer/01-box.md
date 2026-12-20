# Box<T>

Box adalah smart pointer untuk menyimpan nilai pada heap dengan ownership tunggal.

## Membuat Box

```rust
fn main() {
    let angka = Box::new(10);
    println!("{}", angka);
}
```

Box berguna ketika:
- Ukuran tipe perlu diketahui melalui pointer, misalnya recursive type.
- Data besar ingin dipindahkan tanpa menyalin seluruh isi.
- Kepemilikan heap tunggal diperlukan.

## Recursive type

Tipe recursive dapat memiliki ukuran yang tidak diketahui secara langsung. Box memberi ukuran pointer yang tetap.

```rust
enum Daftar {
    Kosong,
    Node(i32, Box<Daftar>),
}

fn main() {
    let data = Daftar::Node(
        10,
        Box::new(Daftar::Node(20, Box::new(Daftar::Kosong))),
    );

    match data {
        Daftar::Node(nilai, _) => println!("{}", nilai),
        Daftar::Kosong => println!("Kosong"),
    }
}
```

## Box bukan solusi default

Untuk koleksi elemen sejenis, gunakan Vec. Box digunakan ketika kebutuhan ownership dan layout memang memerlukannya.

## Latihan

Buat enum recursive sederhana untuk pohon biner menggunakan Box.
