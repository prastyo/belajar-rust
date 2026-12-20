# Proyek 1: Kalkulator CLI

Kalkulator command line untuk mempraktikkan fungsi, parsing input, match, Result, dan unit test.

## Menjalankan

Dari folder proyek:

```bash
cargo run -- + 10 5
cargo run -- - 10 5
cargo run -- '*' 10 5
cargo run -- / 10 5
```

Gunakan tanda kutip pada operator `*` jika shell menganggapnya sebagai wildcard.

## Menguji

```bash
cargo test
```

## Latihan pengembangan

- Tambahkan operator modulus untuk bilangan bulat.
- Tambahkan validasi agar hanya menerima angka finite.
- Pisahkan logika kalkulator ke module.
- Tambahkan integration test untuk alur command line.

Proyek ini sengaja sederhana agar fokus pada konsep dasar Rust.
