# Match guard dan if let chains

## Match guard

Match guard menambahkan kondisi boolean pada sebuah arm:

```rust
fn main() {
    let angka = Some(10);

    match angka {
        Some(nilai) if nilai > 5 => println!("Lebih dari lima"),
        Some(_) => println!("Lima atau kurang"),
        None => println!("Tidak ada nilai"),
    }
}
```

Guard ditulis setelah pola menggunakan `if`.

## @ binding

Operator `@` memungkinkan sebuah nilai dicocokkan sekaligus diberi nama:

```rust
fn main() {
    let angka = 8;

    match angka {
        nilai @ 1..=10 => println!("Rentang valid: {}", nilai),
        _ => println!("Di luar rentang"),
    }
}
```

## let else

`let else` cocok ketika program ingin mengambil pola tertentu dan keluar lebih awal jika tidak cocok:

```rust
fn nama_pertama(input: Option<String>) {
    let Some(nama) = input else {
        println!("Nama tidak tersedia");
        return;
    };

    println!("Nama: {}", nama);
}
```

## Latihan

Buat fungsi yang menerima Option angka. Gunakan let else untuk menangani None, lalu klasifikasikan angka menggunakan match guard.
