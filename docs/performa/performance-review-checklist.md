# Checklist performance review

Performance review memastikan perubahan tidak menambah biaya runtime secara tidak perlu.

## Baseline

- [ ] Workload representatif tersedia.
- [ ] Ukuran input tercatat.
- [ ] Versi compiler dan dependency tercatat.
- [ ] Build release digunakan.
- [ ] Hasil benchmark diulang.

## CPU

- [ ] Algoritma sesuai skala data.
- [ ] Tidak ada loop atau query berulang yang tidak perlu.
- [ ] Parallelism digunakan hanya jika menguntungkan.
- [ ] Blocking operation tidak menahan async executor.

## Memori

- [ ] Data besar diproses streaming jika sesuai.
- [ ] Buffer memiliki batas.
- [ ] Clone dan alokasi berulang ditinjau.
- [ ] Cache memiliki TTL dan batas ukuran.

## Database dan jaringan

- [ ] Query penting memiliki execution plan yang sesuai.
- [ ] Connection pool dibatasi.
- [ ] Timeout tersedia.
- [ ] Pagination digunakan untuk data besar.
- [ ] Retry tidak menghasilkan efek ganda.

## Kesimpulan

Catat perubahan sebelum dan sesudah, ukuran sampel, variasi, dan keterbatasan pengukuran. Jangan menyatakan peningkatan tanpa data.
