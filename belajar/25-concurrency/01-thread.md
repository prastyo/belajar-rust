# Thread dan concurrency

Concurrency memungkinkan beberapa pekerjaan berjalan secara tumpang tindih. Pada sistem multi-core, thread juga dapat berjalan secara paralel.

Rust menyediakan module `std::thread` untuk membuat thread OS.

## Membuat thread

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let pekerja = thread::spawn(|| {
        for angka in 1..=5 {
            println!("Thread pekerja: {}", angka);
            thread::sleep(Duration::from_millis(100));
        }
    });

    for angka in 1..=3 {
        println!("Thread utama: {}", angka);
    }

    pekerja.join().expect("thread pekerja gagal");
}
```

`thread::spawn` membuat thread baru dan mengembalikan JoinHandle. Method `join` menunggu thread selesai.

## Mengapa join penting?

Jika main selesai, proses dapat berakhir sebelum pekerjaan yang tidak ditunggu menyelesaikan tugasnya. Gunakan join ketika hasil pekerjaan perlu dipastikan selesai.

## move pada closure thread

Thread dapat hidup lebih lama daripada scope pemanggil. Karena itu, data yang ditangkap closure sering perlu dipindahkan menggunakan `move`.

```rust
use std::thread;

fn main() {
    let pesan = String::from("Halo dari thread");

    let pekerja = thread::spawn(move || {
        println!("{}", pesan);
    });

    pekerja.join().unwrap();
}
```

Closure memiliki ownership atas String yang dipindahkan.

## Panic pada thread

Jika thread panic, `join` menghasilkan Err. Hindari mengabaikan hasil join jika kegagalan thread berpengaruh pada kebenaran aplikasi.

## Latihan

Buat dua thread yang mengerjakan perhitungan berbeda. Tunggu keduanya dengan join dan tampilkan hasilnya di thread utama.
