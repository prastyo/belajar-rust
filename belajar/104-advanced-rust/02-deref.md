# Deref dan DerefMut

Trait Deref memungkinkan tipe bertindak seperti reference ke tipe lain pada konteks tertentu. DerefMut menyediakan akses mutable.

## Contoh Box

Box dapat digunakan seperti nilai yang ditunjuk karena mengimplementasikan Deref.

    fn main() {
        let angka = Box::new(10);
        println!("{}", *angka);
    }

## Deref coercion

Compiler dapat melakukan coercion reference secara otomatis pada konteks tertentu.

    fn tampilkan(teks: &str) {
        println!("{}", teks);
    }

    fn main() {
        let pesan = String::from("Rust");
        tampilkan(&pesan);
    }

String dapat diperlakukan sebagai string slice melalui deref coercion.

## Kapan implementasi sendiri?

Implementasikan Deref jika tipe benar-benar berperilaku seperti wrapper pointer. Jangan menggunakannya hanya untuk mempersingkat akses field karena dapat membuat API membingungkan.

## Latihan

Buat wrapper sederhana untuk String dan pelajari bagaimana Deref memengaruhi pemanggilan method.
