# Pattern matching dengan match

`match` digunakan untuk mencocokkan sebuah nilai dengan beberapa pola. Setiap kemungkinan harus ditangani, sehingga compiler dapat membantu memastikan pencocokan lengkap.

## Match sederhana

```rust
fn main() {
    let kode = 2;

    match kode {
        1 => println!("Satu"),
        2 => println!("Dua"),
        3 => println!("Tiga"),
        _ => println!("Kode lain"),
    }
}
```

Pola `_` merupakan wildcard untuk nilai yang belum dicocokkan.

## Match menghasilkan nilai

```rust
fn main() {
    let kode = 2;

    let nama = match kode {
        1 => "Satu",
        2 => "Dua",
        3 => "Tiga",
        _ => "Tidak dikenal",
    };

    println!("{}", nama);
}
```

## Beberapa pola dalam satu arm

```rust
fn main() {
    let hari = 6;

    match hari {
        1..=5 => println!("Hari kerja"),
        6 | 7 => println!("Akhir pekan"),
        _ => println!("Nomor hari tidak valid"),
    }
}
```

Rentang inklusif ditulis dengan `..=`.

## if let untuk satu pola

Jika hanya satu pola yang ingin diperiksa, `if let` dapat membuat kode lebih ringkas:

```rust
fn main() {
    let pilihan = Some(10);

    if let Some(nilai) = pilihan {
        println!("Nilai: {}", nilai);
    }
}
```

## Latihan

Buat pencocokan untuk kode status pesanan:
- 1: Menunggu.
- 2: Diproses.
- 3: Selesai.
- Selain itu: Tidak dikenal.

Gunakan `match` dan simpan hasilnya ke variabel.
