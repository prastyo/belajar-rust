# Cargo workspace untuk proyek multi-crate

Workspace mengelola beberapa package dalam satu repository dan berbagi target directory serta konfigurasi tertentu.

## Struktur contoh

    rust-workspace/
    ├── Cargo.toml
    ├── aplikasi/
    │   ├── Cargo.toml
    │   └── src/main.rs
    └── domain/
        ├── Cargo.toml
        └── src/lib.rs

## Root manifest

    [workspace]
    members = ["aplikasi", "domain"]
    resolver = "2"

## Dependency antar package

Package aplikasi dapat menambahkan dependency path ke package domain. Pastikan nama package dan crate sesuai.

## Perintah workspace

    cargo check --workspace
    cargo test --workspace
    cargo fmt --all -- --check

## Shared dependency

Workspace dapat mengelola dependency bersama melalui workspace.dependencies. Ini membantu menjaga versi konsisten.

## Latihan

Pisahkan aplikasi inventaris menjadi crate domain, storage, dan binary. Tentukan dependency satu arah agar domain tidak bergantung pada detail database.
