# Interior mutability dan Cell

Interior mutability memungkinkan perubahan nilai melalui akses yang secara luar terlihat immutable, dengan aturan pemeriksaan tertentu.

## Cell

Cell<T> menyediakan interior mutability untuk tipe yang dapat dipindahkan masuk dan keluar. Cell tidak memberikan reference langsung ke isi seperti RefCell.

## Contoh

    use std::cell::Cell;

    fn main() {
        let nilai = Cell::new(10);
        nilai.set(20);

        println!("{}", nilai.get());
    }

Cell cocok untuk tipe Copy pada pola penggunaan umum.

## RefCell

RefCell memeriksa aturan borrowing saat runtime dan dapat meminjam nilai melalui borrow atau borrow_mut. Konflik borrow dapat menyebabkan panic.

## Thread safety

Cell dan RefCell tidak Sync. Untuk shared mutable state lintas thread, gunakan primitive sinkronisasi seperti Mutex atau RwLock sesuai kebutuhan.

## Latihan

Buat struct penghitung yang menyimpan Cell<u32>. Bandingkan desainnya dengan struct yang menggunakan field mutable biasa.
