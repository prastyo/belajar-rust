# RwLock dan read-write synchronization

RwLock memungkinkan banyak pembaca atau satu penulis mengakses data pada satu waktu.

## Perbedaan Mutex dan RwLock

- Mutex memberikan satu lock eksklusif.
- RwLock dapat memberikan beberapa read lock atau satu write lock.

RwLock berguna ketika pembacaan jauh lebih sering daripada penulisan, tetapi tidak selalu lebih cepat daripada Mutex.

## Contoh

    use std::sync::RwLock;

    fn main() {
        let data = RwLock::new(10);

        {
            let baca = data.read().unwrap();
            println!("{}", *baca);
        }

        {
            let mut tulis = data.write().unwrap();
            *tulis += 5;
        }
    }

## Poisoning

Jika thread panic ketika memegang lock, lock dapat menjadi poisoned. Tentukan kebijakan apakah data masih dapat dipakai atau harus dipulihkan.

## Deadlock

Jangan mengambil beberapa lock dalam urutan yang tidak konsisten. Hindari menahan lock selama operasi jaringan atau pekerjaan lambat.

## Latihan

Buat cache in-memory yang memakai RwLock. Uji pembacaan paralel dan penulisan, lalu bandingkan dengan Mutex.
