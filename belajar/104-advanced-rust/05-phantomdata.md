# PhantomData dan marker type

PhantomData adalah tipe zero-sized yang memberi tahu compiler bahwa sebuah tipe secara logis memiliki hubungan dengan tipe atau lifetime tertentu.

## Kegunaan

- Menandai ownership atau borrowing secara logis.
- Mengatur variance.
- Memengaruhi auto trait seperti Send dan Sync.
- Membuat type-state pattern.

## Contoh marker

    use std::marker::PhantomData;

    struct Meter;
    struct Second;

    struct Nilai<Unit> {
        nilai: f64,
        marker: PhantomData<Unit>,
    }

    fn main() {
        let jarak = Nilai::<Meter> {
            nilai: 10.0,
            marker: PhantomData,
        };

        println!("{}", jarak.nilai);
    }

Meter dan Second dapat digunakan sebagai marker tipe sehingga nilai dengan satuan berbeda tidak mudah tertukar.

## Type-state pattern

Marker type dapat mewakili status object pada waktu kompilasi, misalnya koneksi belum dibuka dan koneksi sudah siap. Method dapat dibatasi hanya untuk state tertentu.

## Latihan

Buat tipe koneksi dengan state Disconnected dan Connected. Pastikan method kirim hanya tersedia pada state Connected.
