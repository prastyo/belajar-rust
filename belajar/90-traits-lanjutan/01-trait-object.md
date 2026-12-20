# Trait object dan dynamic dispatch

Trait object memungkinkan nilai dari tipe berbeda digunakan melalui satu interface perilaku pada runtime.

## Trait object

    trait Bentuk {
        fn luas(&self) -> f64;
    }

    struct Lingkaran {
        radius: f64,
    }

    impl Bentuk for Lingkaran {
        fn luas(&self) -> f64 {
            std::f64::consts::PI * self.radius * self.radius
        }
    }

    fn tampilkan_luas(bentuk: &dyn Bentuk) {
        println!("{}", bentuk.luas());
    }

## Static vs dynamic dispatch

- Generic dengan trait bound umumnya menggunakan static dispatch melalui monomorphization.
- Trait object seperti dyn Trait menggunakan dynamic dispatch melalui vtable.

Static dispatch dapat memberi peluang optimasi lebih besar. Dynamic dispatch berguna ketika koleksi berisi beberapa tipe implementor yang berbeda.

## Object safety

Tidak semua trait dapat digunakan sebagai trait object. Trait harus memenuhi aturan dyn compatibility.

## Latihan

Buat dua tipe bentuk berbeda yang mengimplementasikan trait Bentuk. Simpan keduanya dalam koleksi trait object dan hitung luas masing-masing.
