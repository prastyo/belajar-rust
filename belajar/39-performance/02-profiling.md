# Profiling aplikasi Rust

Profiling membantu mengetahui bagian program yang paling banyak menggunakan CPU, memori, atau waktu.

## Benchmark sederhana

Untuk pengukuran yang serius, gunakan framework benchmark yang sesuai. Benchmark mikro dapat dipengaruhi compiler, CPU scaling, cache, dan kondisi mesin.

## Criterion

Criterion adalah library benchmark populer untuk Rust.

Tambahkan dependency dev:

```toml
[dev-dependencies]
criterion = "0.5"

[[bench]]
name = "hitung"
harness = false
```

Contoh file `benches/hitung.rs`:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn jumlahkan(data: &[u64]) -> u64 {
    data.iter().sum()
}

fn benchmark_jumlahkan(c: &mut Criterion) {
    let data: Vec<u64> = (0..10_000).collect();

    c.bench_function("jumlahkan 10000 angka", |b| {
        b.iter(|| jumlahkan(black_box(&data)))
    });
}

criterion_group!(benches, benchmark_jumlahkan);
criterion_main!(benches);
```

Jalankan:

```bash
cargo bench
```

Periksa versi Criterion dan sesuaikan dependency dengan dokumentasi yang berlaku.

## Profiling CPU

Tool seperti perf pada Linux atau profiler dari platform dapat membantu melihat fungsi yang menghabiskan CPU. Pilih tool sesuai sistem operasi.

## Interpretasi hasil

- Jalankan beberapa iterasi.
- Gunakan data yang realistis.
- Hindari menjalankan workload lain yang berat bersamaan.
- Catat hardware dan versi compiler.
- Jangan menyimpulkan peningkatan dari satu pengukuran.

## Latihan

Bandingkan dua implementasi pemrosesan data menggunakan benchmark. Dokumentasikan hasil dan alasan memilih implementasi.
