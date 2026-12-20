use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone, Default)]
struct AppState {
    produk: Arc<RwLock<HashMap<u64, Produk>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Produk {
    id: u64,
    kode: String,
    nama: String,
    stok: u32,
}

#[derive(Debug, Deserialize)]
struct ProdukInput {
    kode: String,
    nama: String,
    stok: u32,
}

async fn health() -> &'static str {
    "OK"
}

async fn daftar_produk(State(state): State<AppState>) -> Json<Vec<Produk>> {
    let data = state.produk.read().await;
    let mut hasil: Vec<Produk> = data.values().cloned().collect();
    hasil.sort_by_key(|item| item.id);
    Json(hasil)
}

async fn detail_produk(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Produk>, StatusCode> {
    let data = state.produk.read().await;
    data.get(&id).cloned().map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn tambah_produk(
    State(state): State<AppState>,
    Json(input): Json<ProdukInput>,
) -> Result<(StatusCode, Json<Produk>), StatusCode> {
    if input.kode.trim().is_empty() || input.nama.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut data = state.produk.write().await;
    let id = data.keys().max().copied().unwrap_or(0) + 1;

    let produk = Produk {
        id,
        kode: input.kode,
        nama: input.nama,
        stok: input.stok,
    };

    data.insert(id, produk.clone());
    Ok((StatusCode::CREATED, Json(produk)))
}

async fn ubah_produk(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(input): Json<ProdukInput>,
) -> Result<Json<Produk>, StatusCode> {
    if input.kode.trim().is_empty() || input.nama.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut data = state.produk.write().await;
    let produk = data.get_mut(&id).ok_or(StatusCode::NOT_FOUND)?;

    produk.kode = input.kode;
    produk.nama = input.nama;
    produk.stok = input.stok;

    Ok(Json(produk.clone()))
}

async fn hapus_produk(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, StatusCode> {
    let mut data = state.produk.write().await;
    data.remove(&id).map(|_| StatusCode::NO_CONTENT).ok_or(StatusCode::NOT_FOUND)
}

#[tokio::main]
async fn main() {
    let state = AppState::default();

    let app = Router::new()
        .route("/health", get(health))
        .route("/products", get(daftar_produk).post(tambah_produk))
        .route("/products/{id}", get(detail_produk).put(ubah_produk).delete(hapus_produk))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("gagal membuka port 3000");

    println!("API berjalan di http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server gagal");
}
