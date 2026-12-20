# Rekursi dan batas stack

Rekursi adalah teknik ketika fungsi memanggil dirinya sendiri untuk menyelesaikan submasalah.

## Contoh faktorial

    fn faktorial(n: u64) -> u64 {
        if n <= 1 {
            1
        } else {
            n * faktorial(n - 1)
        }
    }

Fungsi memiliki base case agar pemanggilan berhenti.

## Risiko rekursi

Rekursi yang terlalu dalam dapat menghabiskan stack. Rust tidak menjamin tail-call optimization umum, sehingga jangan mengandalkan rekursi sangat dalam tanpa analisis.

## Alternatif iteratif

    fn faktorial_iteratif(n: u64) -> u64 {
        let mut hasil = 1;

        for angka in 1..=n {
            hasil *= angka;
        }

        hasil
    }

Versi iteratif tidak menambah frame fungsi untuk setiap langkah.

## Overflow

Faktorial tumbuh sangat cepat. Gunakan checked_mul atau tipe big integer jika rentang u64 tidak cukup.

## Latihan

Implementasikan faktorial secara rekursif dan iteratif. Tambahkan test untuk nilai kecil dan kasus overflow.
