# Multi-tenant dan isolasi data

Multi-tenant adalah arsitektur ketika satu aplikasi melayani beberapa organisasi atau pelanggan dengan data yang harus terisolasi.

## Model umum

- Database per tenant.
- Schema per tenant.
- Shared database dengan tenant_id pada setiap tabel.

Setiap model memiliki trade-off operasional dan keamanan.

## Tenant context

Tenant ID harus berasal dari konteks autentikasi yang tepercaya. Jangan mempercayai tenant_id dari request body tanpa memeriksa bahwa pengguna memang memiliki akses ke tenant tersebut.

## Isolasi query

Setiap query yang membaca atau mengubah data tenant harus menerapkan filter tenant secara konsisten. Satu query yang lupa filter dapat menyebabkan kebocoran data lintas tenant.

## Index dan constraint

Pertimbangkan composite index dan unique constraint yang menyertakan tenant_id jika keunikan hanya berlaku di dalam tenant.

## Testing

Buat test yang memastikan pengguna tenant A tidak dapat membaca, mengubah, atau menghapus data tenant B, termasuk melalui ID resource yang diketahui.

## Latihan

Rancang tabel produk multi-tenant dan daftar test untuk memastikan isolasi tenant berlaku pada seluruh endpoint CRUD.
