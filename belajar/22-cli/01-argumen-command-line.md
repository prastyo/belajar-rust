# Argumen command line

Program CLI dapat menerima parameter dari terminal. Standard library menyediakan `std::env::args`.

## Membaca argumen

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    for (indeks, argumen) in args.iter().enumerate() {
        println!("{}: {}", indeks, argumen);
    }
}
```

Elemen pertama biasanya berisi path atau nama program. Argumen pengguna dimulai dari indeks berikutnya.

## Contoh aplikasi sederhana

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Penggunaan: program <nama>");
        return;
    }

    println!("Halo, {}!", args[1]);
}
```

Jalankan dengan:

```bash
cargo run -- Budi
```

Tanda `--` memisahkan argumen Cargo dari argumen yang dikirim ke program.

## Validasi argumen

Jangan mengakses indeks sebelum memastikan jumlah argumen mencukupi. Input terminal juga perlu divalidasi, misalnya saat mengubah teks menjadi angka.

## Latihan

Buat program yang menerima dua angka dari command line dan menampilkan hasil penjumlahannya. Tangani argumen yang kurang dan input angka yang tidak valid.
