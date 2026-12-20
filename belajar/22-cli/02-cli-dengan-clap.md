# CLI menggunakan Clap

Untuk aplikasi command line yang memiliki banyak opsi, library Clap membantu mendefinisikan argumen dan menghasilkan pesan bantuan.

## Dependency

Tambahkan ke Cargo.toml:

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

## Contoh derive

```rust
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about = "Contoh aplikasi CLI")]
struct Args {
    /// Nama pengguna
    nama: String,

    /// Jumlah pengulangan
    #[arg(short, long, default_value_t = 1)]
    jumlah: u32,
}

fn main() {
    let args = Args::parse();

    for _ in 0..args.jumlah {
        println!("Halo, {}!", args.nama);
    }
}
```

Clap membaca argumen, memvalidasi tipe, dan menyediakan opsi bantuan seperti `--help`.

## Menjalankan

```bash
cargo run -- Budi --jumlah 3
cargo run -- --help
```

## Kapan memakai Clap?

Untuk program sangat kecil, std::env::args dapat mencukupi. Untuk CLI yang membutuhkan opsi, subcommand, validasi, dan help otomatis, Clap lebih mudah dipelihara.

## Latihan

Buat CLI pengelola stok dengan subcommand tambah, lihat, dan hapus. Mulailah dari definisi argumen sebelum mengimplementasikan penyimpanan data.
