# Rc dan RefCell

`Rc<T>` memungkinkan beberapa owner berbagi data pada satu thread. `RefCell<T>` memeriksa aturan borrowing saat runtime.

## Rc untuk shared ownership

```rust
use std::rc::Rc;

fn main() {
    let data = Rc::new(String::from("Data bersama"));

    let a = Rc::clone(&data);
    let b = Rc::clone(&data);

    println!("{} {}", a, b);
    println!("Jumlah owner: {}", Rc::strong_count(&data));
}
```

Rc menggunakan reference counting non-atomic dan tidak cocok untuk berbagi antar thread.

## RefCell untuk interior mutability

```rust
use std::cell::RefCell;

fn main() {
    let nilai = RefCell::new(10);

    *nilai.borrow_mut() += 5;

    println!("{}", nilai.borrow());
}
```

Borrow checker biasa bekerja saat kompilasi. RefCell memeriksa aturan borrow saat runtime. Pelanggaran aturan dapat menyebabkan panic.

## Rc<RefCell<T>>

Kombinasi ini memungkinkan shared ownership dan mutasi pada satu thread. Namun, penggunaan berlebihan dapat membuat alur kepemilikan sulit dipahami.

## Siklus reference

Rc dapat membentuk siklus yang membuat data tidak pernah dibebaskan. Pelajari Weak untuk memutus hubungan ownership yang tidak perlu menjadi strong reference.

## Latihan

Buat dua pemilik Rc yang berbagi RefCell berisi counter. Ubah nilai melalui salah satu pemilik dan baca dari pemilik lainnya.
