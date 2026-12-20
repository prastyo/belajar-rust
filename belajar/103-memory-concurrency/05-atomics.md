# Atomic types dan memory ordering

Atomic types memungkinkan operasi tertentu dilakukan secara atomik tanpa menggunakan lock.

## Atomic counter

    use std::sync::atomic::{AtomicUsize, Ordering};

    fn main() {
        let counter = AtomicUsize::new(0);
        counter.fetch_add(1, Ordering::SeqCst);

        println!("{}", counter.load(Ordering::SeqCst));
    }

## Ordering

Memory ordering menentukan jaminan urutan dan visibilitas operasi antar thread. Pilihan umum:
- Relaxed.
- Acquire.
- Release.
- AcqRel.
- SeqCst.

SeqCst memberikan model urutan global yang lebih kuat, tetapi dapat memiliki biaya. Pilihan ordering yang lebih lemah memerlukan pemahaman mendalam tentang invariant concurrency.

## Jangan optimasi ordering terlalu dini

Gunakan primitive tingkat tinggi seperti Mutex atau channel jika sudah mencukupi. Atomic dengan ordering yang salah dapat menghasilkan bug sulit direproduksi.

## Latihan

Buat counter atomic yang digunakan beberapa thread. Mulai dengan SeqCst, lalu pelajari mengapa perubahan ordering memerlukan bukti kebenaran.
