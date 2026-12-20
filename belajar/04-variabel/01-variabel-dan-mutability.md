# Variabel dan mutability

## Mendeklarasikan variabel

Rust menggunakan kata kunci `let` untuk mendeklarasikan variabel.

```rust
fn main() {
    let nama = "Budi";
    let umur = 30;

    println!("{} berusia {} tahun.", nama, umur);
}
```

Compiler dapat menyimpulkan tipe data dari nilai yang diberikan. Proses ini disebut type inference.

## Variabel bersifat immutable secara default

Kode berikut menghasilkan error:

```rust
fn main() {
    let jumlah = 10;
    jumlah = 20;
}
```

Secara default, binding variabel tidak dapat diberi nilai ulang.

## Menggunakan mut

Tambahkan kata kunci `mut` jika nilai perlu diubah:

```rust
fn main() {
    let mut jumlah = 10;
    println!("Awal: {}", jumlah);

    jumlah = 20;
    println!("Setelah diubah: {}", jumlah);
}
```

Gunakan mut hanya jika memang diperlukan. Immutable binding membantu menjaga kode lebih mudah dipahami karena nilainya tidak berubah setelah dideklarasikan.

## Tipe data tetap harus sesuai

```rust
fn main() {
    let mut jumlah = 10;
    jumlah = 20;
    // jumlah = "dua puluh"; // tidak valid: tipe tidak cocok
}
```

`mut` mengizinkan perubahan nilai, bukan perubahan tipe data.

## Shadowing

Shadowing menggunakan kembali nama binding dengan deklarasi `let` baru:

```rust
fn main() {
    let angka = 5;
    let angka = angka + 1;
    let angka = angka * 2;

    println!("Angka: {}", angka);
}
```

Shadowing berbeda dari mutability. Shadowing membuat binding baru dan dapat menghasilkan tipe baru:

```rust
fn main() {
    let teks = "  42  ";
    let teks = teks.trim();
    let angka: u32 = teks.parse().expect("teks harus berupa angka");

    println!("Angka: {}", angka);
}
```

## Latihan

1. Buat binding `nama` dan `kota`.
2. Buat variabel mutable untuk menghitung jumlah barang.
3. Gunakan shadowing untuk mengubah teks angka menjadi integer.
4. Coba hilangkan `mut` dari variabel yang nilainya diubah dan amati error compiler.

## Ringkasan

- `let`: membuat binding immutable.
- `let mut`: membuat binding mutable.
- Shadowing: membuat binding baru dengan nama yang sama.
- Mutability tidak berarti tipe data dapat berubah.
