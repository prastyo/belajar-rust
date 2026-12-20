# Memproses CSV besar secara streaming dan paralel

CSV besar dapat diproses secara bertahap agar penggunaan memori tetap terkendali.

## Streaming

Baca satu record pada satu waktu menggunakan CSV reader. Hindari mengumpulkan seluruh record ke Vec jika ukuran file tidak diketahui atau sangat besar.

## Paralelisme

Jika transformasi setiap record independen dan CPU-bound, data dapat dibagi ke beberapa worker. Pastikan urutan hasil dan penanganan error tetap jelas.

## Backpressure

Batasi jumlah record yang menunggu diproses. Jika producer membaca lebih cepat daripada worker, buffer yang tidak terbatas dapat menghabiskan memori.

## Output

Tulis hasil secara bertahap. Jika proses gagal, gunakan file sementara dan rename setelah selesai agar output parsial tidak dianggap final.

## Latihan

Rancang pipeline CSV dengan reader, validator, worker transformasi, dan writer. Tetapkan batas buffer serta strategi ketika satu record invalid.
