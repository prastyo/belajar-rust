# Module dan visibility

Module membantu mengatur kode menjadi bagian yang lebih terstruktur. Dengan module, nama dan akses item dapat dikelola secara jelas.

## Module sederhana

```rust
mod utilitas {
    pub fn sapa() {
        println!("Halo dari module utilitas");
    }
}

fn main() {
    utilitas::sapa();
}
```

Kata kunci `mod` membuat module. Kata kunci `pub` membuat fungsi dapat diakses dari luar module.

## Item private secara default

Item di dalam module bersifat private secara default. Contoh:

```rust
mod produk {
    fn validasi() {
        println!("Validasi produk");
    }

    pub fn buat() {
        validasi();
    }
}

fn main() {
    produk::buat();
}
```

Fungsi `validasi` dapat dipanggil dari dalam module produk, tetapi tidak dapat dipanggil langsung dari main.

## Submodule

```rust
mod gudang {
    pub mod stok {
        pub fn tampilkan() {
            println!("Data stok");
        }
    }
}

fn main() {
    gudang::stok::tampilkan();
}
```

## use

`use` membawa path ke scope agar pemanggilan lebih ringkas:

```rust
use std::collections::HashMap;

fn main() {
    let mut data = HashMap::new();
    data.insert("TAS-01", 10);
}
```

## super dan crate

- `self` mengacu pada module saat ini.
- `super` mengacu pada parent module.
- `crate` mengacu pada root crate saat ini.

## Latihan

Pisahkan fungsi pengelolaan produk ke module tersendiri. Jadikan hanya fungsi yang memang diperlukan dari luar sebagai public.
