# Graph dan traversal BFS/DFS

Graph terdiri dari vertex dan edge. Graph dapat berarah atau tidak berarah, berbobot atau tidak berbobot.

## Representasi adjacency list

Untuk graph yang relatif sparse, adjacency list sering efisien:

    let mut graph: Vec<Vec<usize>> = vec![vec![], vec![], vec![]];

Tambahkan hubungan dengan memasukkan indeks node tetangga ke daftar.

## Breadth-first search

BFS mengunjungi node berdasarkan jarak level. Untuk graph tidak berbobot, BFS dapat digunakan mencari jarak lintasan terpendek dari satu sumber.

Gunakan VecDeque sebagai queue.

## Depth-first search

DFS menjelajahi satu cabang sedalam mungkin sebelum kembali. DFS dapat diimplementasikan dengan recursion atau stack eksplisit.

## visited set

Gunakan array boolean atau HashSet untuk menandai node yang sudah dikunjungi agar traversal tidak berulang tanpa akhir pada graph yang memiliki siklus.

## Latihan

Buat graph tidak berarah sederhana. Implementasikan BFS dan DFS, lalu tampilkan urutan kunjungan dari node awal.
