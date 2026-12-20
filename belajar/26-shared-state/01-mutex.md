# Shared state dengan Mutex

Kadang beberapa thread perlu mengakses data yang sama. Mutex menyediakan mekanisme untuk membatasi akses agar hanya satu thread memegang lock pada satu waktu.

## Mutex sederhana

```rust
use std::sync::Mutex;

fn main() {
    let nilai = Mutex::new(10);

    {
        let mut terkunci = nilai.lock().expect("mutex poisoned");
        *terkunci += 5;
    }

    println!("{:?}", nilai);
}
```

Method `lock` mengembalikan guard. Guard memberikan akses ke data dan melepaskan lock ketika guard keluar dari scope.

## Mengapa perlu scope?

Lock yang dipegang terlalu lama dapat mengurangi concurrency atau menyebabkan deadlock jika lock diambil dalam urutan yang tidak konsisten.

## Mutex bukan pengganti desain yang baik

Gunakan Mutex ketika state memang perlu dibagi. Jika data dapat dikirim melalui channel atau dimiliki satu thread, message passing sering lebih sederhana.

## Latihan

Buat Mutex yang menyimpan counter. Ubah nilainya dalam satu scope, lepaskan guard, lalu baca nilai akhirnya.
