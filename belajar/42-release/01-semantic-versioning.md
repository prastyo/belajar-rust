# Semantic Versioning pada crate Rust

Semantic Versioning menggunakan format MAJOR.MINOR.PATCH.

- MAJOR: perubahan tidak kompatibel.
- MINOR: penambahan fitur yang kompatibel.
- PATCH: perbaikan bug yang kompatibel.

Contoh versi `1.4.2` berarti major 1, minor 4, patch 2.

## API publik

Pada library, perubahan API publik dapat berdampak pada pengguna. Perubahan nama fungsi, penghapusan field publik, atau perubahan tipe return dapat menjadi breaking change.

## Dependency version requirement

Cargo.toml mendukung version requirement. Contoh:

```toml
[dependencies]
serde = "1"
```

Penulisan tersebut merupakan version requirement, bukan jaminan bahwa hanya satu patch tertentu yang dipakai. Cargo.lock mencatat versi yang terpilih untuk aplikasi.

## Changelog

Catat perubahan penting:
- Fitur baru.
- Perbaikan bug.
- Perubahan API.
- Breaking changes.
- Perubahan dependency yang berdampak.

## Latihan

Buat changelog untuk library contoh dan klasifikasikan perubahan sebagai major, minor, atau patch.
