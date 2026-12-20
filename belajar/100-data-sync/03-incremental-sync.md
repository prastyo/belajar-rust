# Incremental synchronization dan checkpoint

Incremental sync hanya memproses data yang berubah sejak sinkronisasi sebelumnya. Tujuannya mengurangi waktu proses dan beban sistem.

## Sumber perubahan

- Timestamp modified_at.
- Change tracking dari database.
- Change data capture.
- File modification time.
- Hash record.
- Sequence number atau version.

Setiap metode memiliki batasan. Timestamp file tidak selalu menunjukkan perubahan isi yang tepat, sedangkan hash membutuhkan pembacaan dan pemrosesan data.

## Checkpoint

Checkpoint menyimpan posisi atau versi terakhir yang berhasil diproses.

Jangan memajukan checkpoint sebelum perubahan data berhasil disimpan. Jika proses gagal di tengah batch, checkpoint harus memungkinkan pemulihan tanpa melewatkan record.

## At-least-once processing

Sistem incremental sering memproses record yang sama lebih dari sekali. Karena itu, operasi penyimpanan sebaiknya idempotent.

## Sinkronisasi penuh

Tetap sediakan mekanisme full reconciliation berkala untuk menemukan data yang mungkin terlewat akibat perubahan sumber atau checkpoint yang rusak.

## Latihan

Rancang incremental sync dari file sumber ke database. Tentukan sumber perubahan, checkpoint, retry, dan proses rekonsiliasi penuh.
