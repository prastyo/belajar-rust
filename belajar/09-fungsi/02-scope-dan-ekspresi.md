# Scope, blok, dan ekspresi

## Apa itu scope?

Scope adalah wilayah kode tempat sebuah binding dapat digunakan.

```rust
fn main() {
    let nama = "Budi";

    {
        let kota = "Jepara";
        println!("{} dari {}", nama, kota);
    }

    println!("{}", nama);
    // println!("{}", kota); // error: kota sudah di luar scope
}
```

Binding `kota` hanya tersedia di dalam blok tempat binding tersebut dideklarasikan.

## Blok sebagai expression

Blok dapat menghasilkan nilai melalui expression terakhir:

```rust
fn main() {
    let hasil = {
        let harga = 100;
        let jumlah = 3;

        harga * jumlah
    };

    println!("Total: {}", hasil);
}
```

Tidak ada titik koma pada expression terakhir di dalam blok.

## Fungsi dan scope

Parameter fungsi hanya tersedia di dalam fungsi tersebut. Variabel lokal fungsi juga tidak otomatis tersedia di fungsi lain.

```rust
fn cetak_total(total: u32) {
    println!("Total: {}", total);
}

fn main() {
    let harga = 100;
    let jumlah = 3;
    let total = harga * jumlah;

    cetak_total(total);
}
```

Data dikirim melalui parameter dan hasil dikembalikan melalui return value. Konsep ownership akan menjelaskan lebih jauh bagaimana nilai dipindahkan atau dipinjam saat melewati fungsi.

## Latihan

Buat blok yang menghitung subtotal, lalu gunakan hasil blok tersebut untuk menghitung pajak di fungsi utama. Pastikan variabel sementara tidak digunakan di luar scope-nya.
