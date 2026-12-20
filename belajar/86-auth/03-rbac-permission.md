# Role-based access control dan permission

Role-based access control (RBAC) mengelompokkan permission ke dalam role. Pengguna memperoleh hak akses berdasarkan role yang diberikan.

## Konsep

- User: identitas pengguna.
- Role: kelompok tanggung jawab.
- Permission: tindakan yang diizinkan.
- Resource: objek yang diakses.

Contoh permission:
- product.view
- product.create
- product.update
- product.delete
- stock.adjust

## Periksa izin di server

Menyembunyikan tombol pada frontend bukan kontrol keamanan. Server harus memeriksa permission pada setiap endpoint dan operasi.

## Least privilege

Berikan hak minimum yang diperlukan. Hindari role administrator untuk pekerjaan operasional sehari-hari.

## Resource-level authorization

Permission umum belum tentu cukup. Pengguna mungkin hanya boleh melihat data department atau tenant tertentu. Periksa scope resource setelah autentikasi.

## Audit

Catat tindakan sensitif seperti perubahan role, penghapusan data, dan perubahan stok. Simpan actor, waktu, resource, dan hasil operasi.

## Latihan

Buat matriks role dan permission untuk aplikasi inventaris. Tambahkan test yang memastikan user tanpa permission tidak dapat mengubah stok.
