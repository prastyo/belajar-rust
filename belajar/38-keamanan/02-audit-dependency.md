# Audit dependency Rust

Dependency pihak ketiga mempercepat pengembangan, tetapi juga menambah permukaan risiko.

## Periksa dependency

Perintah dasar:

```bash
cargo tree
cargo audit
```

`cargo tree` menampilkan dependency graph. `cargo audit` dari proyek RustSec memeriksa advisory keamanan yang diketahui.

Pasang cargo-audit sesuai dokumentasi resmi proyeknya sebelum menjalankan perintah tersebut.

## Prinsip memilih crate

- Pilih crate yang aktif dipelihara.
- Periksa dokumentasi dan lisensi.
- Hindari dependency yang tidak diperlukan.
- Periksa jumlah dependency transitif.
- Perbarui dependency secara terencana.
- Uji aplikasi setelah pembaruan.

## Cargo.lock

Untuk aplikasi, simpan Cargo.lock agar versi dependency yang digunakan dapat direproduksi. Untuk library, kebijakan Cargo.lock dapat berbeda karena pengguna library menyelesaikan dependency dalam proyek mereka.

## Supply chain

Gunakan sumber dependency yang tepercaya, review perubahan lockfile, dan jangan menjalankan script build dari dependency yang tidak dipahami tanpa menilai risikonya.

## Latihan

Jalankan cargo tree pada proyek contoh. Identifikasi dependency langsung dan transitif, lalu dokumentasikan alasan setiap dependency utama digunakan.
