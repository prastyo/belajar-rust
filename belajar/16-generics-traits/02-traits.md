# Traits

Trait mendefinisikan perilaku yang dapat diimplementasikan oleh beberapa tipe. Konsepnya mirip interface pada beberapa bahasa lain, tetapi aturan dan kemampuannya tidak identik.

## Mendefinisikan trait

```rust
trait Ringkasan {
    fn ringkasan(&self) -> String;
}
```

Trait di atas mewajibkan tipe implementor menyediakan method `ringkasan`.

## Implementasi trait

```rust
trait Ringkasan {
    fn ringkasan(&self) -> String;
}

struct Artikel {
    judul: String,
    penulis: String,
}

impl Ringkasan for Artikel {
    fn ringkasan(&self) -> String {
        format!("{} ditulis oleh {}", self.judul, self.penulis)
    }
}

fn main() {
    let artikel = Artikel {
        judul: String::from("Belajar Rust"),
        penulis: String::from("Budi"),
    };

    println!("{}", artikel.ringkasan());
}
```

## Default implementation

Trait dapat menyediakan implementasi default:

```rust
trait Sapaan {
    fn sapa(&self) {
        println!("Halo!");
    }
}
```

Tipe implementor dapat memakai implementasi default atau menggantinya.

## Trait bound

Trait bound membatasi tipe generik agar memiliki perilaku tertentu:

```rust
fn cetak<T: std::fmt::Display>(nilai: T) {
    println!("{}", nilai);
}

fn main() {
    cetak(100);
    cetak("Rust");
}
```

Tipe T harus mengimplementasikan Display.

## Derive

Untuk trait standar tertentu, compiler dapat membuat implementasi otomatis:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Produk {
    kode: String,
}
```

Gunakan derive hanya untuk trait yang sesuai dengan makna tipe tersebut.

## Latihan

Buat trait `Deskripsi` dengan method yang mengembalikan String. Implementasikan pada dua struct berbeda dan panggil method-nya.
