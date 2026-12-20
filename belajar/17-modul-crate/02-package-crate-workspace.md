# Package, crate, dan workspace

Istilah package, crate, dan workspace sering muncul saat menggunakan Cargo.

## Crate

Crate adalah unit kompilasi Rust. Crate dapat berupa:
- Binary crate: menghasilkan executable.
- Library crate: menghasilkan library yang dapat digunakan crate lain.

## Package

Package adalah unit distribusi Cargo yang memiliki file `Cargo.toml`. Satu package dapat berisi satu atau beberapa crate sesuai aturan Cargo.

Contoh package binary sederhana:

```text
aplikasi/
├── Cargo.toml
└── src/
    └── main.rs
```

Contoh library:

```bash
cargo new utilitas --lib
```

Cargo akan membuat `src/lib.rs`.

## Workspace

Workspace mengelola beberapa package dalam satu repository.

Contoh konfigurasi root:

```toml
[workspace]
members = [
    "aplikasi",
    "utilitas",
]
resolver = "2"
```

Struktur:

```text
workspace/
├── Cargo.toml
├── aplikasi/
│   ├── Cargo.toml
│   └── src/main.rs
└── utilitas/
    ├── Cargo.toml
    └── src/lib.rs
```

Workspace berguna ketika beberapa package perlu dikembangkan dan diuji bersama.

## Perintah terkait

```bash
cargo new nama-aplikasi
cargo new nama-library --lib
cargo check --workspace
cargo test --workspace
```

## Latihan

Buat workspace yang memiliki satu binary package dan satu library package. Panggil fungsi dari library melalui binary package.
