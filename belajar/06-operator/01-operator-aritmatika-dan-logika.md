# Operator aritmatika, perbandingan, dan logika

Operator digunakan untuk membentuk perhitungan dan kondisi.

## Operator aritmatika

| Operator | Arti |
|---|---|
| `+` | Penjumlahan |
| `-` | Pengurangan |
| `*` | Perkalian |
| `/` | Pembagian |
| `%` | Sisa pembagian |

```rust
fn main() {
    let a: i32 = 17;
    let b: i32 = 5;

    println!("Tambah: {}", a + b);
    println!("Kurang: {}", a - b);
    println!("Kali: {}", a * b);
    println!("Bagi integer: {}", a / b);
    println!("Sisa: {}", a % b);
}
```

Pembagian dua integer menghasilkan integer. Karena itu, `17 / 5` menghasilkan `3`, bukan `3.4`.

## Operator perbandingan

Operator `==`, `!=`, `<`, `>`, `<=`, dan `>=` menghasilkan nilai boolean.

```rust
fn main() {
    let stok = 12;
    let batas_minimum = 5;

    println!("Stok cukup: {}", stok >= batas_minimum);
}
```

## Operator logika

- `&&`: AND, kedua kondisi harus true.
- `||`: OR, salah satu kondisi true.
- `!`: NOT, membalik nilai boolean.

```rust
fn main() {
    let aktif = true;
    let stok = 8;

    let dapat_dijual = aktif && stok > 0;
    println!("Dapat dijual: {}", dapat_dijual);
}
```

Operator `&&` dan `||` menggunakan short-circuit evaluation. Operand kanan tidak selalu dievaluasi jika hasil sudah dapat ditentukan dari operand kiri.

## Overflow integer

Operasi integer dapat overflow jika hasil melewati rentang tipe. Perilaku overflow bergantung pada konteks build dan operasi yang digunakan. Untuk menangani batas secara eksplisit, gunakan method seperti `checked_add`, `saturating_add`, atau `wrapping_add` sesuai kebutuhan.

```rust
fn main() {
    let nilai: u8 = 250;

    println!("{:?}", nilai.checked_add(10));
    println!("{}", nilai.saturating_add(10));
    println!("{}", nilai.wrapping_add(10));
}
```

## Latihan

Buat program untuk menghitung subtotal dari harga dan jumlah barang. Tambahkan kondisi boolean untuk menentukan apakah stok memenuhi jumlah yang diminta.
