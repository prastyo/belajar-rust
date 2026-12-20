# Perulangan loop dan while

Perulangan digunakan untuk menjalankan blok kode berulang kali.

## loop

`loop` menjalankan blok tanpa kondisi berhenti otomatis. Gunakan `break` untuk keluar.

```rust
fn main() {
    let mut hitung = 0;

    loop {
        hitung += 1;
        println!("Perulangan ke-{}", hitung);

        if hitung == 3 {
            break;
        }
    }
}
```

## while

`while` menjalankan blok selama kondisi bernilai true.

```rust
fn main() {
    let mut stok = 3;

    while stok > 0 {
        println!("Stok tersisa: {}", stok);
        stok -= 1;
    }

    println!("Stok habis");
}
```

Pastikan kondisi akhirnya dapat menjadi false. Jika tidak, perulangan berjalan terus.

## break dengan nilai

Pada `loop`, `break` dapat mengembalikan nilai:

```rust
fn main() {
    let mut hitung = 0;

    let hasil = loop {
        hitung += 1;

        if hitung == 5 {
            break hitung * 2;
        }
    };

    println!("Hasil: {}", hasil);
}
```

Nilai dari `break` menjadi hasil expression loop.

## continue

`continue` melewati sisa instruksi pada iterasi saat ini dan melanjutkan iterasi berikutnya.

```rust
fn main() {
    let mut angka = 0;

    while angka < 5 {
        angka += 1;

        if angka == 3 {
            continue;
        }

        println!("{}", angka);
    }
}
```

## Latihan

Buat program yang menghitung mundur dari 10 sampai 1, lalu menampilkan "Mulai!". Gunakan `while`.
