# Struktur data tree

Tree adalah struktur data hierarkis yang terdiri dari node dan hubungan parent-child.

## Binary tree

Binary tree membatasi setiap node memiliki paling banyak dua child. Di Rust, recursive type dapat menggunakan Box untuk menyimpan node pada heap.

    #[derive(Debug)]
    struct Node {
        nilai: i32,
        kiri: Option<Box<Node>>,
        kanan: Option<Box<Node>>,
    }

## Traversal

Traversal yang umum:
- Preorder: node, kiri, kanan.
- Inorder: kiri, node, kanan.
- Postorder: kiri, kanan, node.
- Level order: per level menggunakan antrean.

## Ownership

Box memberikan ownership tunggal pada child node. Untuk struktur yang memiliki hubungan parent-child kompleks, desain ownership perlu dipikirkan lebih hati-hati.

## Binary search tree

Binary search tree menjaga nilai pada subtree kiri lebih kecil dan subtree kanan lebih besar sesuai aturan comparator. Jika tidak seimbang, operasi dapat memburuk menjadi O(n).

## Latihan

Buat binary tree kecil dan implementasikan traversal inorder. Tambahkan test untuk tree kosong dan tree dengan beberapa node.
