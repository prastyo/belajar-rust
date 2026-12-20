# Integration test dan dokumentasi

Integration test menguji library dari sudut pandang pemakai eksternal.

## Struktur integration test

Untuk package library, buat file di folder `tests`:

```text
proyek/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    └── integrasi.rs
```

Isi `src/lib.rs`:

```rust
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}
```

Isi `tests/integrasi.rs`:

```rust
use nama_package::tambah;

#[test]
fn penjumlahan_berhasil() {
    assert_eq!(tambah(2, 3), 5);
}
```

Ganti `nama_package` dengan nama package pada Cargo.toml, menggunakan aturan penamaan crate Rust.

## Menjalankan integration test

```bash
cargo test
cargo test --test integrasi
```

Integration test mengakses API publik crate. Fungsi private tidak dapat dipanggil langsung dari integration test.

## Dokumentasi dengan rustdoc

Komentar dokumentasi menggunakan tiga garis miring:

```rust
/// Mengembalikan hasil penjumlahan dua angka.
///
/// # Contoh
///
/// ```
/// assert_eq!(nama_package::tambah(2, 3), 5);
/// ```
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}
```

Contoh kode pada dokumentasi dapat dijalankan sebagai doctest.

Buat dokumentasi:

```bash
cargo doc --open
```

Jalankan seluruh test termasuk doctest:

```bash
cargo test
```

## Latihan

Buat satu library kecil dengan fungsi publik, unit test, integration test, dan dokumentasi contoh. Pastikan seluruh test lulus.
