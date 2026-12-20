# Derive macro

Derive macro menghasilkan implementasi trait berdasarkan struktur tipe.

## Contoh derive standar

```rust
#[derive(Debug, Clone, PartialEq)]
struct Produk {
    kode: String,
    stok: u32,
}

fn main() {
    let produk = Produk {
        kode: String::from("TAS-01"),
        stok: 10,
    };

    let salinan = produk.clone();

    println!("{:?}", produk);
    assert_eq!(produk, salinan);
}
```

- Debug memungkinkan format `{:?}`.
- Clone menyediakan method clone.
- PartialEq menyediakan perbandingan kesetaraan.

## Custom derive

Custom derive biasanya dibuat sebagai procedural macro dalam crate terpisah dengan tipe crate khusus. Topik ini lebih lanjut dan memerlukan pemahaman token stream serta parsing sintaks.

## Jangan derive sembarangan

Trait yang di-derive harus sesuai dengan semantik tipe. Misalnya, PartialEq hanya tepat jika kesetaraan field memang mewakili kesetaraan domain.

## Latihan

Tambahkan derive Debug, Clone, dan PartialEq pada struct produk. Uji bahwa clone memiliki nilai yang sama.
