#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("gagal membuka port 3001");

    println!("Server berjalan di http://127.0.0.1:3001");
    axum::serve(listener, api_test_lab::app())
        .await
        .expect("server gagal");
}
