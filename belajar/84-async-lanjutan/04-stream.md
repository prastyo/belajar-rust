# Stream asynchronous

Stream adalah abstraksi untuk menghasilkan beberapa nilai asynchronous dari waktu ke waktu. Konsepnya mirip iterator, tetapi setiap langkah dapat menunggu operasi asynchronous.

## Stream vs Iterator

- Iterator menghasilkan item secara sinkron.
- Stream menghasilkan item secara asynchronous.
- Stream cocok untuk data jaringan, event, atau hasil query bertahap.

## Ekosistem Stream

Trait Stream tersedia melalui ekosistem futures dan crate terkait. Tokio menyediakan beberapa channel dan utilitas yang dapat digunakan untuk membangun alur stream.

## Backpressure

Saat consumer lebih lambat daripada producer, sistem perlu membatasi buffer atau memperlambat producer. Tanpa batas, memori dapat meningkat.

## Error dalam stream

Tentukan apakah satu error menghentikan seluruh stream atau hanya record terkait yang dilewati. Catat error dan jumlah item yang gagal.

## Latihan

Rancang pipeline yang menerima event asynchronous, memvalidasi setiap event, dan mengirim hasil valid ke consumer dengan kapasitas buffer terbatas.
