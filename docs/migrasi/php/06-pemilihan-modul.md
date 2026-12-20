# Memilih modul PHP yang tepat untuk dimigrasikan

Tidak semua modul perlu dipindahkan ke Rust. Gunakan matriks sederhana untuk menentukan prioritas.

## Kriteria penilaian

| Kriteria | Pertanyaan |
|---|---|
| Bottleneck | Apakah proses terbukti lambat atau boros resource? |
| Batas modul | Apakah input dan output jelas? |
| Ketergantungan | Apakah modul sangat terikat session atau framework? |
| Risiko bisnis | Apakah kegagalan dapat ditangani dan di-rollback? |
| Testability | Apakah hasil dapat dibandingkan secara otomatis? |
| Manfaat | Apakah Rust memberi manfaat yang terukur? |

## Kandidat yang sering cocok

- Pemrosesan file besar.
- Worker batch.
- Transformasi data.
- Service API mandiri.
- Komponen CPU-bound.

## Kandidat yang perlu pertimbangan lebih

- Modul yang sangat terikat session.
- Workflow dengan banyak state tersembunyi.
- Halaman CRUD sederhana tanpa masalah performa.
- Modul yang bergantung pada library PHP khusus dan sulit diganti.

## Skor prioritas

Beri skor 1 sampai 5 untuk setiap kriteria dan tulis alasan. Jangan hanya menjumlahkan angka; risiko kritis dapat menjadi alasan untuk menunda migrasi meskipun skor manfaat tinggi.

## Latihan

Pilih tiga modul aplikasi yang dikenal. Buat penilaian berdasarkan kriteria di atas dan tentukan satu kandidat pilot beserta alasan dan rencana rollback.
