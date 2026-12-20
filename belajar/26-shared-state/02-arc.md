# Berbagi kepemilikan dengan Arc

`Arc<T>` adalah atomic reference counting pointer untuk berbagi ownership data antar thread.

## Arc dan Mutex

Contoh counter yang dibagikan ke beberapa thread:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut pekerja = Vec::new();

    for _ in 0..5 {
        let counter_thread = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            let mut nilai = counter_thread.lock().unwrap();
            *nilai += 1;
        });

        pekerja.push(handle);
    }

    for handle in pekerja {
        handle.join().unwrap();
    }

    println!("Hasil: {}", *counter.lock().unwrap());
}
```

## Mengapa Arc dan bukan Rc?

- `Rc<T>` menggunakan reference counting non-atomic dan tidak ditujukan untuk berbagi antar thread.
- `Arc<T>` menggunakan atomic reference counting sehingga dapat digunakan untuk shared ownership lintas thread jika tipe di dalamnya memenuhi aturan keamanan thread.

Arc sendiri tidak membuat data otomatis mutable. Mutex pada contoh digunakan untuk sinkronisasi perubahan data.

## Deadlock

Deadlock dapat terjadi ketika thread saling menunggu lock yang dipegang thread lain. Hindari memegang lock terlalu lama dan tetapkan urutan pengambilan lock yang konsisten.

## Latihan

Modifikasi contoh counter agar jumlah thread dan kenaikan counter dapat diatur. Pastikan seluruh thread selesai sebelum hasil dibaca.
