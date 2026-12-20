# Testing lanjutan: fixture, panic, dan test boundary

Test yang baik tidak hanya menguji satu contoh normal. Test juga perlu memeriksa batas, input tidak valid, dan perilaku ketika operasi gagal.

## Menguji nilai batas

```rust
fn diskon(persen: u8, harga: u64) -> Option<u64> {
    if persen > 100 {
        return None;
    }

    Some(harga - (harga * persen as u64 / 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diskon_nol_persen() {
        assert_eq!(diskon(0, 100_000), Some(100_000));
    }

    #[test]
    fn diskon_seratus_persen() {
        assert_eq!(diskon(100, 100_000), Some(0));
    }

    #[test]
    fn diskon_di_atas_seratus_ditolak() {
        assert_eq!(diskon(101, 100_000), None);
    }
}
```

Contoh ini sederhana; aplikasi nyata perlu mempertimbangkan overflow pada perkalian dan aturan pembulatan.

## Menguji panic

```rust
#[test]
#[should_panic]
fn contoh_panic() {
    panic!("kondisi yang diharapkan");
}
```

Gunakan test panic hanya jika panic memang bagian dari kontrak fungsi. Untuk kegagalan normal, lebih baik gunakan Result.

## Test fixture

Fixture adalah data atau kondisi awal yang dipakai oleh beberapa test. Buat helper function untuk menghindari setup yang berulang, tetapi pastikan setiap test tetap independen.

## Test tidak boleh bergantung urutan

Test harus dapat dijalankan sendiri maupun bersama seluruh test suite. Hindari berbagi state global yang berubah antar test.

## Latihan

Buat test untuk fungsi validasi pesanan yang mencakup input normal, batas minimum, batas maksimum, dan input tidak valid.
