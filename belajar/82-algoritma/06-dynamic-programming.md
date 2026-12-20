# Dasar dynamic programming

Dynamic programming menyelesaikan masalah dengan memecahnya menjadi submasalah yang hasilnya dapat digunakan kembali.

## Fibonacci rekursif

Implementasi rekursif naif menghitung submasalah yang sama berulang kali sehingga pertumbuhannya eksponensial.

## Memoization

Simpan hasil submasalah yang sudah dihitung agar tidak dihitung ulang.

## Tabulation

Bangun hasil dari kasus paling kecil menuju kasus yang lebih besar menggunakan tabel.

    fn fibonacci(n: usize) -> u64 {
        if n < 2 {
            return n as u64;
        }

        let mut dp = vec![0_u64; n + 1];
        dp[1] = 1;

        for i in 2..=n {
            dp[i] = dp[i - 1] + dp[i - 2];
        }

        dp[n]
    }

## Tentukan state dan transisi

Langkah penting:
1. Definisikan state.
2. Tentukan base case.
3. Tentukan relasi transisi.
4. Tentukan urutan perhitungan.
5. Tentukan apakah seluruh tabel perlu disimpan.

## Latihan

Selesaikan masalah tangga: seseorang dapat naik satu atau dua anak tangga. Hitung jumlah cara mencapai anak tangga ke-n dan jelaskan state serta transisinya.
