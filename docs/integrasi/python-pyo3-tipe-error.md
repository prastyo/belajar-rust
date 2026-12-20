# Error handling dan tipe data pada binding Python-Rust

Saat Rust dipanggil dari Python, tipe data dan error perlu diterjemahkan dengan jelas.

## Pemetaan tipe

Tipe sederhana seperti integer, float, boolean, dan string relatif mudah dipetakan. Struktur kompleks memerlukan keputusan tentang representasi dan ownership.

## Error lintas bahasa

Error Rust perlu diterjemahkan menjadi exception Python yang sesuai. Jangan mengembalikan pesan internal yang mengandung secret atau detail sistem.

## Ownership

Data yang disalin melintasi batas bahasa dapat memiliki biaya. Untuk data besar, pertimbangkan buffer dan strategi kepemilikan yang didukung binding.

## Validasi input

Validasi tetap diperlukan pada sisi Rust meskipun Python sudah melakukan validasi. Extension module dapat dipanggil dari berbagai konteks.

## Latihan

Buat fungsi binding yang menerima daftar angka, mengembalikan hasil agregasi, dan melempar exception Python ketika input tidak memenuhi aturan.
