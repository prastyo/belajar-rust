# Enum dan match

Enum mendefinisikan tipe yang nilainya dapat berupa salah satu dari beberapa varian.

## Enum sederhana

```rust
enum StatusPesanan {
    Menunggu,
    Diproses,
    Dikirim,
    Selesai,
}

fn main() {
    let status = StatusPesanan::Diproses;

    match status {
        StatusPesanan::Menunggu => println!("Menunggu"),
        StatusPesanan::Diproses => println!("Sedang diproses"),
        StatusPesanan::Dikirim => println!("Dalam pengiriman"),
        StatusPesanan::Selesai => println!("Selesai"),
    }
}
```

Compiler memastikan seluruh varian ditangani.

## Enum dengan data

Setiap varian dapat membawa data yang berbeda:

```rust
enum Hasil {
    Berhasil(u32),
    Gagal(String),
}

fn main() {
    let hasil = Hasil::Berhasil(200);

    match hasil {
        Hasil::Berhasil(kode) => println!("Kode: {}", kode),
        Hasil::Gagal(pesan) => println!("Error: {}", pesan),
    }
}
```

## Option

Rust menggunakan `Option<T>` untuk nilai yang mungkin ada atau tidak ada.

```rust
fn cari_stok(kode: &str) -> Option<u32> {
    if kode == "TAS-01" {
        Some(10)
    } else {
        None
    }
}

fn main() {
    match cari_stok("TAS-01") {
        Some(stok) => println!("Stok: {}", stok),
        None => println!("Produk tidak ditemukan"),
    }
}
```

`Some` membawa nilai, sedangkan `None` menunjukkan tidak ada nilai.

## Latihan

Buat enum StatusPembayaran dengan varian Menunggu, Berhasil, dan Gagal(String). Gunakan match untuk menampilkan pesan yang sesuai.
