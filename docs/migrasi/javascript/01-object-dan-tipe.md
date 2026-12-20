# Migrasi JavaScript ke Rust: object dan tipe data

JavaScript menggunakan dynamic typing dan object yang fleksibel. Rust menggunakan tipe statis dan struktur data yang lebih eksplisit.

## Object menjadi struct

JavaScript:

```javascript
const produk = {
  kode: "TAS-01",
  nama: "Tas",
  stok: 10
};
```

Rust:

```rust
struct Produk {
    kode: String,
    nama: String,
    stok: u32,
}

fn main() {
    let produk = Produk {
        kode: String::from("TAS-01"),
        nama: String::from("Tas"),
        stok: 10,
    };

    println!("{} {}", produk.kode, produk.stok);
}
```

Struct membuat field dan tipe data diketahui compiler.

## undefined dan null menjadi Option

JavaScript memiliki undefined dan null. Rust menggunakan Option untuk menyatakan nilai yang mungkin tidak ada.

```rust
fn cari_produk(kode: &str) -> Option<String> {
    if kode == "TAS-01" {
        Some(String::from("Tas"))
    } else {
        None
    }
}
```

## Array menjadi Vec atau array tetap

Pilih Vec jika jumlah elemen berubah. Pilih array jika panjang elemen diketahui saat kompilasi.

## Object dinamis

Jika bentuk data benar-benar dinamis, pertimbangkan HashMap atau tipe JSON seperti Value dari serde_json. Untuk model domain aplikasi, struct biasanya lebih aman dan mudah dirawat.

## Latihan

Ubah object JavaScript produk menjadi struct Rust. Buat fungsi pencarian yang mengembalikan Option.
