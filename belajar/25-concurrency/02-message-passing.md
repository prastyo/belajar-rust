# Message passing dengan channel

Channel memungkinkan thread mengirim data kepada thread lain tanpa berbagi state secara langsung.

## Channel mpsc

Standard library menyediakan channel multi-producer, single-consumer (mpsc).

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (pengirim, penerima) = mpsc::channel();

    thread::spawn(move || {
        let pesan = String::from("Pesan dari thread");
        pengirim.send(pesan).expect("gagal mengirim pesan");
    });

    let diterima = penerima.recv().expect("channel ditutup");
    println!("{}", diterima);
}
```

- `send` mengirim nilai.
- `recv` menunggu pesan.
- `try_recv` mencoba menerima tanpa menunggu.

## Ownership pada channel

Nilai yang dikirim berpindah ke penerima. Hal ini membuat thread tidak mengakses data yang sama secara sembarangan.

## Mengirim beberapa pesan

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for nomor in 1..=3 {
            tx.send(nomor).unwrap();
        }
    });

    for pesan in rx {
        println!("Diterima: {}", pesan);
    }
}
```

Iterasi receiver berakhir ketika seluruh sender ditutup dan semua pesan yang dikirim sudah diterima.

## Latihan

Buat producer yang mengirim beberapa data stok ke thread consumer. Consumer menghitung total data yang diterima.
