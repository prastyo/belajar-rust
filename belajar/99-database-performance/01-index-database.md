# Index database dan optimasi query

Index membantu database menemukan baris tanpa harus membaca seluruh tabel. Namun, index menambah biaya storage dan write.

## Jenis index

Database relasional menyediakan beberapa jenis index dengan karakteristik berbeda. Jenis dan sintaks bergantung pada database.

## Kolom index

Pilih kolom berdasarkan:
- Filter yang sering digunakan.
- Join.
- Sorting.
- Selectivity.
- Pola query nyata.

Index komposit perlu mempertimbangkan urutan kolom dan pola prefix query.

## Execution plan

Gunakan execution plan untuk melihat bagaimana database menjalankan query. Periksa scan, seek, join, sort, estimasi row, dan actual row jika tersedia.

## Jangan menambah index tanpa pengukuran

Index berlebihan dapat memperlambat insert, update, dan delete. Uji query sebelum dan sesudah perubahan pada data representatif.

## Parameterized query

Gunakan parameter binding dan periksa rencana query pada nilai yang mewakili variasi distribusi data.

## Latihan

Pilih query laporan yang sering berjalan lambat. Analisis execution plan, usulkan index, dan bandingkan latency serta biaya write setelah perubahan.
