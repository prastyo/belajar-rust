# BTreeMap dan BTreeSet

BTreeMap dan BTreeSet menyimpan elemen dalam urutan key. Keduanya berguna ketika data perlu ditelusuri secara terurut atau berdasarkan rentang.

## BTreeMap

    use std::collections::BTreeMap;

    fn main() {
        let mut stok = BTreeMap::new();

        stok.insert("TAS-03", 10);
        stok.insert("TAS-01", 25);
        stok.insert("TAS-02", 15);

        for (kode, jumlah) in &stok {
            println!("{}: {}", kode, jumlah);
        }
    }

Iterasi BTreeMap mengikuti urutan key.

## BTreeSet

BTreeSet menyimpan nilai unik secara terurut.

    use std::collections::BTreeSet;

    fn main() {
        let mut kode = BTreeSet::new();
        kode.insert("C");
        kode.insert("A");
        kode.insert("B");

        for item in kode {
            println!("{}", item);
        }
    }

## Perbandingan dengan HashMap

- HashMap umumnya cocok untuk lookup berdasarkan key tanpa kebutuhan urutan.
- BTreeMap menjaga key dalam urutan dan mendukung operasi rentang.

Pilih berdasarkan pola akses dan ukur performa pada data nyata.

## Latihan

Buat BTreeMap tanggal ke jumlah produksi. Tampilkan data dari tanggal paling awal ke paling akhir.
