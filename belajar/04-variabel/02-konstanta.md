# Konstanta

Konstanta menyimpan nilai yang tidak berubah dan harus memiliki anotasi tipe data.

```rust
const BATAS_MAKSIMAL: u32 = 100;

fn main() {
    println!("Batas: {}", BATAS_MAKSIMAL);
}
```

## Aturan konstanta

- Harus menggunakan kata kunci `const`.
- Harus mencantumkan tipe data.
- Nama konstanta lazim ditulis dengan huruf kapital dan underscore.
- Nilainya harus berupa constant expression yang dapat dievaluasi saat kompilasi.
- Konstanta tidak memiliki `mut`.

## Perbedaan let dan const

| Aspek | let | const |
|---|---|---|
| Anotasi tipe | Dapat diinferensikan | Wajib |
| Nilai dapat diubah | Dengan `mut` | Tidak |
| Lingkup | Sesuai scope | Sesuai scope |
| Evaluasi | Saat program berjalan atau kompilasi sesuai konteks | Harus constant expression |

## Contoh

```rust
const PAJAK_PERSEN: f64 = 0.11;

fn main() {
    let harga: f64 = 100_000.0;
    let total = harga + (harga * PAJAK_PERSEN);

    println!("Total: {}", total);
}
```

## Latihan

Buat konstanta `BIAYA_ADMIN` bertipe integer, lalu hitung total pembayaran dari harga barang dan biaya admin.
