# Kalender kerja dan perhitungan hari kerja

Perhitungan hari kerja berbeda dari selisih hari kalender. Sistem produksi, payroll, dan SLA sering memiliki kalender kerja khusus.

## Data kalender

Model kalender dapat menyimpan:
- Tanggal.
- Apakah hari kerja.
- Jenis hari.
- Keterangan libur.
- Aturan shift atau departemen jika diperlukan.

## Jangan mengasumsikan Sabtu selalu libur

Aturan hari kerja dapat berbeda menurut perusahaan, departemen, shift, dan periode. Simpan aturan dalam data atau konfigurasi yang dapat dikelola.

## Menghitung hari kerja

Pendekatan umum:
1. Tentukan tanggal awal dan akhir.
2. Ambil kalender pada rentang tersebut.
3. Hitung tanggal yang ditandai sebagai hari kerja.
4. Terapkan aturan inklusif atau eksklusif pada tanggal batas.

## Timezone

Tanggal operasional sebaiknya ditentukan dalam timezone bisnis yang jelas. Timestamp UTC perlu dikonversi sebelum menentukan tanggal lokal.

## Latihan

Buat kalender kerja dengan hari libur khusus dan Sabtu kerja untuk periode tertentu. Hitung jumlah hari kerja antara dua tanggal.
