# Membaca dan menulis file JSON

Materi ini melanjutkan serialisasi dengan menyimpan data JSON ke file.

Pastikan dependency berikut tersedia:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

## Menyimpan JSON

```rust
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
struct Pengaturan {
    tema: String,
    jumlah_data: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pengaturan = Pengaturan {
        tema: String::from("terang"),
        jumlah_data: 25,
    };

    let json = serde_json::to_string_pretty(&pengaturan)?;
    fs::write("pengaturan.json", json)?;

    Ok(())
}
```

## Membaca JSON

```rust
let isi = std::fs::read_to_string("pengaturan.json")?;
let pengaturan: Pengaturan = serde_json::from_str(&isi)?;
println!("{:?}", pengaturan);
```

## Validasi data

Berhasil melakukan deserialisasi belum tentu berarti data memenuhi aturan bisnis. Misalnya jumlah data tidak boleh nol atau nama tidak boleh kosong. Validasi tersebut perlu dilakukan setelah parsing.

## Latihan

Buat file JSON untuk konfigurasi aplikasi. Baca file tersebut, validasi nilainya, dan tampilkan konfigurasi yang telah berhasil dimuat.
