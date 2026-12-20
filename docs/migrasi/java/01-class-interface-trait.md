# Migrasi Java ke Rust: class, interface, dan trait

Java menggunakan class dan interface sebagai bagian utama model object-oriented. Rust menggunakan struct untuk data dan trait untuk mendefinisikan perilaku.

## Class sederhana menjadi struct dan impl

Java:

```java
class Produk {
    String nama;
    int stok;

    Produk(String nama, int stok) {
        this.nama = nama;
        this.stok = stok;
    }
}
```

Rust:

```rust
struct Produk {
    nama: String,
    stok: u32,
}

impl Produk {
    fn baru(nama: String, stok: u32) -> Self {
        Self { nama, stok }
    }

    fn tersedia(&self) -> bool {
        self.stok > 0
    }
}
```

Struct menyimpan data. Blok impl menyediakan method dan associated function.

## Interface menjadi trait

Trait mendefinisikan perilaku yang dapat diimplementasikan oleh tipe berbeda:

```rust
trait BisaDicetak {
    fn cetak(&self);
}
```

Trait tidak sama persis dengan interface Java. Rust memiliki aturan trait coherence, generic bounds, dan trait object yang perlu dipelajari terpisah.

## Inheritance

Rust tidak menggunakan inheritance class untuk berbagi implementasi. Komposisi, trait, dan generic sering digunakan untuk menyusun perilaku.

## Null dan Optional

Java menggunakan null dan Optional. Rust menggunakan Option<T> sebagai tipe eksplisit untuk nilai yang mungkin tidak ada.

## Latihan migrasi

Ubah model Produk dari Java menjadi struct Rust, lalu definisikan trait untuk perilaku ringkasan produk.
