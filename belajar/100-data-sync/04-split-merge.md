# Menangani split dan merge record saat sinkronisasi

Pada sistem perencanaan atau alokasi, satu record dapat dipecah menjadi beberapa record atau beberapa record dapat digabung. Sinkronisasi harus memahami perubahan relasi tersebut.

## Identitas record dan identitas kelompok

Pisahkan:
- Record ID: identitas satu baris atau alokasi.
- Group key: identitas kelompok bisnis.
- Parent ID: hubungan record hasil split dengan sumber.
- Version: versi perubahan jika tersedia.

## Split

Satu record sumber dapat menjadi beberapa record turunan. Jangan hanya membandingkan jumlah baris karena nilai total dan hubungan asal perlu dipertahankan.

## Merge

Beberapa record dapat digabung menjadi satu. Sistem perlu mengetahui record sumber mana yang sudah tidak aktif dan record baru mana yang menggantikannya.

## Audit trail

Simpan informasi perubahan:
- Record sebelum perubahan.
- Record sesudah perubahan.
- Waktu perubahan.
- Sumber perubahan.
- Pengguna atau proses yang melakukan perubahan.

## Validasi total

Untuk kuantitas yang dipecah, periksa bahwa jumlah bagian sesuai dengan total sumber, kecuali aturan bisnis memang mengizinkan perubahan total.

## Latihan

Buat model data untuk satu order yang dialokasikan ke beberapa line. Rancang algoritma untuk mendeteksi split, merge, dan perubahan alokasi tanpa bergantung pada nomor baris spreadsheet.
