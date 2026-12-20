# Copy dan Move

Rust memiliki dua konsep yang perlu dibedakan saat binding digunakan untuk nilai lain: Copy dan Move.

## Tipe Copy

Tipe sederhana seperti integer, boolean, dan char umumnya mengimplementasikan trait `Copy`. Penugasan menyalin nilainya sehingga binding awal tetap dapat digunakan.

```rust
fn main() {
    let angka_a = 10;
    let angka_b = angka_a;

    println!("{} {}", angka_a, angka_b);
}
```

## Tipe yang berpindah (Move)

String tidak mengimplementasikan Copy. Ketika dipindahkan, binding lama tidak lagi dapat digunakan.

```rust
fn main() {
    let teks_a = String::from("Rust");
    let teks_b = teks_a;

    println!("{}", teks_b);
}
```

## Copy bukan berarti semua data disalin

Copy cocok untuk nilai yang dapat disalin dengan sederhana. Tipe yang memiliki resource seperti alokasi heap biasanya menggunakan aturan Move.

## Clone berbeda dari Copy

- Copy terjadi secara implisit untuk tipe yang mengimplementasikannya.
- Clone dipanggil secara eksplisit dan dapat melakukan penyalinan data yang lebih mahal.

```rust
fn main() {
    let teks_a = String::from("Belajar");
    let teks_b = teks_a.clone();

    println!("{} {}", teks_a, teks_b);
}
```

## Move saat pemanggilan fungsi

```rust
fn cetak(teks: String) {
    println!("{}", teks);
}

fn main() {
    let pesan = String::from("Halo");
    cetak(pesan);
    // pesan tidak dapat digunakan lagi di sini
}
```

Pemanggilan fungsi memindahkan ownership ke parameter.

## Latihan

Buat fungsi yang menerima String, lalu amati bahwa variabel pemanggil tidak dapat digunakan setelah pemanggilan. Ulangi dengan tipe integer dan bandingkan perilakunya.
