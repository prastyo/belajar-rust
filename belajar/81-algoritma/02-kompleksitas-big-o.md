# Kompleksitas algoritma Big O

Big O menggambarkan bagaimana kebutuhan waktu atau memori bertumbuh ketika ukuran input meningkat.

## Kompleksitas umum

| Kompleksitas | Gambaran |
|---|---|
| O(1) | Konstan |
| O(log n) | Logaritmik |
| O(n) | Linear |
| O(n log n) | Linear-logaritmik |
| O(n²) | Kuadratik |
| O(2ⁿ) | Eksponensial |

## Contoh O(1)

Mengakses elemen Vector melalui indeks valid umumnya merupakan operasi konstan.

## Contoh O(n)

Mencari nilai dengan iterasi dari awal sampai ditemukan atau data habis.

## Contoh O(n²)

Dua loop bersarang yang masing-masing berjalan sebanyak n kali.

## Waktu dan memori

Algoritma dapat cepat tetapi menggunakan banyak memori, atau hemat memori tetapi lebih lambat. Analisis perlu mempertimbangkan keduanya.

## Big O bukan benchmark

Big O menggambarkan pertumbuhan asimtotik, bukan waktu aktual. Untuk input kecil, konstanta, cache, dan alokasi dapat lebih berpengaruh.

## Latihan

Analisis kompleksitas fungsi pencarian linear, sorting, dan dua loop bersarang. Kemudian ukur implementasinya menggunakan data dengan ukuran berbeda.
