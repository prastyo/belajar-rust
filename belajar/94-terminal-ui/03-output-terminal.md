# Output terminal berwarna dan tabel

Output yang rapi membantu pengguna memahami hasil CLI, tetapi warna tidak boleh menjadi satu-satunya penanda status.

## Warna terminal

Crate seperti owo-colors atau colored dapat membantu memberi warna pada teks terminal. Periksa dukungan terminal dan opsi non-color.

## Aksesibilitas

- Gunakan label teks selain warna.
- Pastikan kontras memadai.
- Hormati environment NO_COLOR jika library mendukung.
- Sediakan output plain text untuk pipeline.

## Tabel

Untuk tabel, pertimbangkan lebar terminal dan teks panjang. Jangan memotong identifier penting tanpa cara melihat detail.

## Output JSON

Jika CLI digunakan script, sediakan mode JSON yang tidak mencampur log manusia ke stdout.

## Latihan

Buat tampilan daftar stok dengan status warna, tetapi tetap tampilkan label "Habis", "Menipis", atau "Aman" agar informasi dapat dipahami tanpa warna.
