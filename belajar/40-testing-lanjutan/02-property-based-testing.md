# Property-based testing

Unit test biasanya memeriksa beberapa input yang dipilih. Property-based testing memeriksa sifat yang seharusnya selalu benar untuk banyak input yang dihasilkan.

## Contoh sifat

Untuk fungsi pembalikan urutan, salah satu sifatnya adalah membalik dua kali menghasilkan urutan semula.

```rust
fn balik<T: Clone>(data: &[T]) -> Vec<T> {
    data.iter().cloned().rev().collect()
}
```

Property yang dapat diuji:
- Panjang hasil sama dengan panjang input.
- Membalik dua kali menghasilkan data awal.
- Elemen hasil merupakan elemen input dalam urutan terbalik.

## Menggunakan proptest

Tambahkan dependency:

```toml
[dev-dependencies]
proptest = "1"
```

Contoh:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn membalik_dua_kali_menghasilkan_data_awal(data in prop::collection::vec(any::<i32>(), 0..100)) {
        let hasil = balik(&balik(&data));
        prop_assert_eq!(hasil, data);
    }
}
```

## Shrinking

Ketika property gagal, library dapat mencari input yang lebih kecil untuk membantu menemukan kasus minimal yang memicu bug.

## Kapan digunakan?

Property-based testing berguna untuk algoritma, parser, validasi, dan fungsi yang memiliki banyak kemungkinan input. Tetap gunakan unit test untuk contoh kasus bisnis yang penting.

## Latihan

Buat property untuk fungsi pengurutan angka: hasil harus terurut dan panjangnya sama dengan input.
