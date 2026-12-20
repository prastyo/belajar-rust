# Generics

Generics memungkinkan fungsi, struct, enum, dan method bekerja dengan beberapa tipe tanpa menulis implementasi terpisah untuk setiap tipe.

## Fungsi generik

```rust
fn pertama<T>(data: &[T]) -> Option<&T> {
    data.first()
}

fn main() {
    let angka = [10, 20, 30];
    let nama = ["Ani", "Budi"];

    println!("{:?}", pertama(&angka));
    println!("{:?}", pertama(&nama));
}
```

`T` adalah parameter tipe. Compiler akan menentukan tipe konkret berdasarkan pemanggilan.

## Struct generik

```rust
struct Pasangan<T> {
    pertama: T,
    kedua: T,
}

fn main() {
    let angka = Pasangan {
        pertama: 10,
        kedua: 20,
    };

    let teks = Pasangan {
        pertama: "kiri",
        kedua: "kanan",
    };

    println!("{} {}", angka.pertama, angka.kedua);
    println!("{} {}", teks.pertama, teks.kedua);
}
```

Kedua field pada contoh memakai tipe T yang sama.

## Beberapa parameter tipe

```rust
struct Hasil<T, E> {
    data: T,
    error: E,
}
```

Tipe generik dapat memiliki lebih dari satu parameter.

## Method generik

```rust
struct Kotak<T> {
    isi: T,
}

impl<T> Kotak<T> {
    fn ambil(&self) -> &T {
        &self.isi
    }
}
```

`impl<T>` menyatakan bahwa implementasi berlaku untuk tipe T.

## Manfaat generics

- Mengurangi duplikasi kode.
- Menjaga keamanan tipe saat kompilasi.
- Membuat abstraksi yang dapat digunakan kembali.

## Latihan

Buat struct generik `Respons<T>` yang menyimpan satu nilai. Tambahkan method untuk meminjam nilai tersebut dan uji dengan integer serta String.
