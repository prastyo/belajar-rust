# Percabangan if dan else

Percabangan memungkinkan program memilih tindakan berdasarkan kondisi.

## Bentuk dasar

```rust
fn main() {
    let stok = 12;

    if stok > 0 {
        println!("Barang tersedia");
    } else {
        println!("Barang habis");
    }
}
```

Kondisi pada `if` harus bertipe `bool`. Rust tidak mengubah integer menjadi boolean secara otomatis.

## else if

```rust
fn main() {
    let nilai = 82;

    if nilai >= 90 {
        println!("Sangat baik");
    } else if nilai >= 75 {
        println!("Baik");
    } else if nilai >= 60 {
        println!("Cukup");
    } else {
        println!("Perlu belajar lagi");
    }
}
```

Kondisi diperiksa dari atas ke bawah. Cabang pertama yang bernilai true akan dijalankan.

## if sebagai expression

Hasil percabangan dapat disimpan ke variabel:

```rust
fn main() {
    let umur = 20;

    let kategori = if umur >= 18 {
        "Dewasa"
    } else {
        "Belum dewasa"
    };

    println!("{}", kategori);
}
```

Setiap cabang harus menghasilkan tipe yang sama atau kompatibel.

## Kondisi gabungan

```rust
fn main() {
    let aktif = true;
    let stok = 10;

    if aktif && stok > 0 {
        println!("Barang dapat diproses");
    }
}
```

## Latihan

Buat program untuk menentukan kategori stok:
- 0: Habis.
- 1 sampai 5: Menipis.
- Lebih dari 5: Aman.

Gunakan `if`, `else if`, dan `else`.
