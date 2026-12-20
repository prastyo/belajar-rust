# Pin dan self-referential future

Pin adalah abstraksi yang menjamin nilai tidak dipindahkan secara sembarangan setelah dipin, sesuai kontrak Unpin dan aturan Pin.

## Mengapa Pin ada?

Beberapa tipe dapat memiliki pointer yang menunjuk ke bagian dirinya sendiri. Memindahkan nilai tersebut setelah pointer terbentuk dapat membuat pointer tidak valid.

## Future asynchronous

Compiler dapat mengubah async function menjadi state machine. Beberapa Future membutuhkan jaminan alamat memori yang stabil saat polling.

## Pin<Box<T>>

Pin<Box<T>> sering digunakan untuk menempatkan nilai pada heap dan menjaga alamat nilai tersebut tetap stabil selama pin aktif.

## Unpin

Tipe yang mengimplementasikan Unpin tidak memerlukan jaminan alamat stabil dari Pin dalam cara yang sama seperti tipe !Unpin.

## Jangan gunakan Pin tanpa kebutuhan

Sebagian besar pemula tidak perlu membuat Pin secara manual. Runtime dan abstraksi Future biasanya menangani detail tersebut.

## Latihan

Baca dokumentasi Pin dan Future pada standard library. Jelaskan hubungan antara pinning, polling, dan self-referential future dengan diagram alur.
