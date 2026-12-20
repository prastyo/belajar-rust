# Parsing teks dan finite state machine

Parsing mengubah teks mentah menjadi struktur yang dapat dipahami program.

## Tahapan parsing

1. Lexing: mengenali token.
2. Parsing: menyusun token berdasarkan grammar.
3. Validasi semantik: memeriksa arti dan aturan data.
4. Eksekusi atau transformasi: menggunakan hasil parsing.

Untuk format sederhana, parser dapat dibuat dengan pemrosesan string. Untuk grammar kompleks, pertimbangkan parser generator atau library yang sesuai.

## Finite state machine

Finite state machine memiliki state dan transisi berdasarkan input. Model ini cocok untuk parser protokol sederhana atau validasi format.

Contoh state:
- Menunggu awal record.
- Membaca field.
- Membaca quoted field.
- Menangani escape.
- Menyelesaikan record.

## Hindari split sederhana untuk format kompleks

CSV dapat memiliki koma dan newline di dalam quoted field. Memisahkan baris menggunakan split(',') tidak cukup untuk parser CSV yang benar. Gunakan crate CSV yang sudah teruji.

## Latihan

Buat parser sederhana untuk format key=value dengan aturan yang jelas. Tolak key kosong, duplikasi key, dan baris yang tidak sesuai format.
