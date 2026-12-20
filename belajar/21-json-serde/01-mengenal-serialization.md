# Serialisasi dan deserialisasi

Serialisasi mengubah data program menjadi format yang dapat disimpan atau dikirim, sedangkan deserialisasi mengubah data tersebut kembali menjadi struktur program.

JSON sering digunakan untuk konfigurasi, pertukaran data REST API, dan penyimpanan dokumen sederhana.

## Menambahkan dependency

Tambahkan Serde dan serde_json ke bagian dependencies pada Cargo.toml:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Cargo akan mengambil versi yang sesuai dengan batas versi tersebut dan mencatat versi terpilih pada Cargo.lock.

## Membuat struct serializable

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Produk {
    kode: String,
    nama: String,
    stok: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let produk = Produk {
        kode: String::from("TAS-01"),
        nama: String::from("Tas"),
        stok: 25,
    };

    let json = serde_json::to_string_pretty(&produk)?;
    println!("{}", json);

    Ok(())
}
```

- `Serialize`: mengubah struct menjadi format serialisasi.
- `Deserialize`: membuat struct dari data serialisasi.
- `derive`: meminta compiler membuat implementasi trait yang diperlukan.

## Deserialisasi JSON

```rust
let json = r#"{"kode":"TAS-01","nama":"Tas","stok":25}"#;
let produk: Produk = serde_json::from_str(json)?;
println!("{:?}", produk);
```

Data JSON harus sesuai dengan bentuk dan tipe field yang diharapkan, kecuali aturan khusus ditambahkan.

## Mengapa menggunakan Result?

Parsing JSON dapat gagal jika format rusak atau tipe field tidak sesuai. Karena itu, fungsi Serde mengembalikan Result dan sebaiknya error ditangani.

## Latihan

Buat struct Barang dengan kode, nama, dan stok. Serialisasikan ke JSON, lalu deserialisasikan kembali dan periksa bahwa nilainya sama.

## Referensi

- <https://serde.rs/>
- <https://docs.rs/serde_json/>
