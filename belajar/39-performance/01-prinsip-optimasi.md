# Prinsip optimasi performa Rust

Rust dapat menghasilkan program yang efisien, tetapi bahasa saja tidak menjamin aplikasi otomatis cepat. Kinerja harus diukur pada workload yang mewakili penggunaan nyata.

## Ukur sebelum mengoptimasi

Tentukan:
- Operasi yang lambat.
- Ukuran input.
- Waktu eksekusi baseline.
- Penggunaan CPU dan memori.
- Variasi hasil pengukuran.

Jangan mengoptimasi bagian yang tidak menjadi bottleneck.

## Hindari clone yang tidak perlu

```rust
fn cetak(teks: &str) {
    println!("{}", teks);
}

fn main() {
    let pesan = String::from("Belajar Rust");
    cetak(&pesan);
}
```

Meminjam data dapat menghindari penyalinan String ketika fungsi hanya perlu membaca.

Namun, clone tidak selalu salah. Jika kepemilikan independen memang diperlukan, clone dapat menjadi pilihan yang tepat.

## Pilih struktur data sesuai kebutuhan

- Vec: akses berdasarkan indeks dan iterasi berurutan.
- HashMap: pencarian berdasarkan key.
- BTreeMap: key terurut.
- VecDeque: operasi dari kedua ujung.

Pilih berdasarkan pola akses, bukan sekadar kebiasaan.

## Alokasi memori

Perhatikan alokasi berulang pada loop. Jika ukuran kapasitas dapat diperkirakan, gunakan `with_capacity` untuk mengurangi realokasi.

```rust
fn main() {
    let mut hasil = Vec::with_capacity(100);

    for angka in 0..100 {
        hasil.push(angka);
    }
}
```

## Build release

Ukur performa menggunakan build release:

```bash
cargo build --release
```

Jangan membandingkan build debug dengan program production yang sudah dioptimasi.

## Latihan

Buat baseline program yang memproses data besar. Ukur waktu sebelum dan sesudah perubahan, lalu catat lingkungan pengujian.
