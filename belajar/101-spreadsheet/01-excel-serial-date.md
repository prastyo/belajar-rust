# Mengonversi serial date Excel

Spreadsheet dapat menyimpan tanggal sebagai angka serial. Angka tersebut mewakili jumlah hari sejak sistem tanggal workbook.

## Mengapa perlu hati-hati?

- Workbook dapat menggunakan date system 1900 atau 1904.
- Nilai cell dapat berupa angka biasa atau tanggal.
- Sebagian file memiliki perilaku kompatibilitas tanggal historis.
- Pecahan angka dapat mewakili waktu dalam satu hari.

Jangan menganggap setiap angka pada kolom tanggal pasti merupakan tanggal.

## Sistem tanggal

Pada workbook yang menggunakan sistem 1900, serial date lazim dikonversi dengan basis 30 Desember 1899 untuk kompatibilitas dengan perilaku historis Excel. Workbook 1904 memiliki basis berbeda.

Periksa date system workbook melalui library spreadsheet yang digunakan.

## Pecahan waktu

Bagian pecahan dari serial date mewakili fraksi hari. Misalnya setengah hari berarti sekitar pukul 12:00.

## Validasi

Tetapkan rentang tanggal yang masuk akal untuk aplikasi. Tolak nilai serial yang di luar rentang dan catat nomor baris sumber.

## Latihan

Buat converter serial date untuk workbook dengan sistem 1900 dan 1904. Uji tanggal batas, pecahan waktu, dan nilai yang tidak valid.
