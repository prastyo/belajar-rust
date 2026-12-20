# Propagasi dan konteks error

Operator `?` mempermudah meneruskan error, tetapi pesan error pada aplikasi nyata perlu memberi konteks.

## Menambahkan konteks sederhana

```rust
use std::fs;
use std::io;

fn baca_pengaturan(path: &str) -> Result<String, String> {
    fs::read_to_string(path)
        .map_err(|error| format!("Gagal membaca {}: {}", path, error))
}

fn main() {
    match baca_pengaturan("pengaturan.toml") {
        Ok(isi) => println!("{}", isi),
        Err(error) => eprintln!("{}", error),
    }
}
```

`map_err` mengubah tipe error sambil menambahkan informasi konteks.

## Menggunakan Box<dyn Error>

Untuk contoh aplikasi kecil yang menggabungkan beberapa jenis error, return type berikut dapat digunakan:

```rust
use std::fs;

fn baca_jumlah(path: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let isi = fs::read_to_string(path)?;
    let jumlah = isi.trim().parse::<u32>()?;

    Ok(jumlah)
}
```

Pendekatan ini praktis untuk aplikasi sederhana. Library publik biasanya lebih baik menyediakan tipe error yang jelas.

## Library pendukung

Pada aplikasi yang lebih besar, crate seperti thiserror dapat membantu mendefinisikan tipe error, sedangkan anyhow dapat membantu aplikasi mengumpulkan error dengan konteks. Pelajari dokumentasi dan pilih sesuai kebutuhan; keduanya bukan bagian dari standard library.

## Jangan gunakan panic untuk error normal

Input salah, file tidak ditemukan, dan kegagalan jaringan merupakan kondisi yang sebaiknya dikembalikan sebagai Result, bukan panic.

## Latihan

Buat fungsi yang membaca file berisi angka, parse menjadi integer, dan menambahkan konteks yang menunjukkan nama file ketika proses gagal.
