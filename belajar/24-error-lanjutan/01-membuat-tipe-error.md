# Membuat tipe error sendiri

Untuk library atau aplikasi yang berkembang, tipe error khusus membuat kegagalan lebih jelas dan terstruktur.

## Enum error

```rust
#[derive(Debug)]
enum KesalahanProduk {
    KodeKosong,
    StokTidakCukup,
}

fn kurangi_stok(kode: &str, stok: u32, jumlah: u32) -> Result<u32, KesalahanProduk> {
    if kode.is_empty() {
        return Err(KesalahanProduk::KodeKosong);
    }

    if jumlah > stok {
        return Err(KesalahanProduk::StokTidakCukup);
    }

    Ok(stok - jumlah)
}

fn main() {
    match kurangi_stok("TAS-01", 10, 3) {
        Ok(sisa) => println!("Sisa stok: {}", sisa),
        Err(error) => eprintln!("Gagal: {:?}", error),
    }
}
```

Enum cocok ketika kegagalan memiliki beberapa kategori yang sudah diketahui.

## Implementasi Display

Untuk pesan yang ramah pengguna, implementasikan trait Display:

```rust
use std::fmt;

#[derive(Debug)]
enum Kesalahan {
    DataKosong,
}

impl fmt::Display for Kesalahan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kesalahan::DataKosong => write!(f, "Data tidak boleh kosong"),
        }
    }
}
```

## Error sebagai bagian API

Tipe error publik merupakan bagian dari kontrak library. Pilih varian dan pesan yang stabil serta tidak membocorkan detail sensitif.

## Latihan

Buat enum error untuk operasi transfer saldo: saldo tidak cukup, jumlah nol, dan akun tujuan tidak ditemukan. Kembalikan Result dari fungsi transfer.
