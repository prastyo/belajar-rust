# Slice pada array dan string

Slice adalah referensi ke bagian berurutan dari koleksi. Slice tidak mengambil alih kepemilikan seluruh koleksi.

## Slice array

```rust
fn jumlahkan(data: &[i32]) -> i32 {
    let mut total = 0;

    for nilai in data {
        total += nilai;
    }

    total
}

fn main() {
    let angka = [10, 20, 30, 40];

    println!("{}", jumlahkan(&angka[1..3]));
    println!("{}", jumlahkan(&angka));
}
```

Tipe `&[i32]` berarti slice yang meminjam elemen bertipe i32.

## Rentang slice

- `&data[0..2]`: indeks 0 dan 1.
- `&data[..2]`: dari awal sampai sebelum indeks 2.
- `&data[1..]`: dari indeks 1 sampai akhir.
- `&data[..]`: seluruh elemen.

Batas akhir rentang tidak disertakan.

## String slice

```rust
fn main() {
    let teks = String::from("Belajar Rust");

    let bagian = &teks[0..7];
    println!("{}", bagian);
}
```

Indeks string adalah offset byte UTF-8, bukan indeks karakter. Rentang yang memotong bagian tengah sebuah karakter UTF-8 dapat menyebabkan panic. Untuk iterasi karakter, gunakan `chars()`.

## Latihan

Buat fungsi yang menerima slice integer dan mengembalikan nilai terbesar. Uji fungsi dengan array penuh dan slice sebagian.
