use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Post {
    id: u32,
    title: String,
    body: String,
}

async fn ambil_post(id: u32) -> Result<Post, Box<dyn std::error::Error>> {
    let url = format!("https://jsonplaceholder.typicode.com/posts/{}", id);

    let post = reqwest::get(url)
        .await?
        .error_for_status()?
        .json::<Post>()
        .await?;

    Ok(post)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let id = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("1"))
        .parse::<u32>()?;

    let post = ambil_post(id).await?;

    println!("ID: {}", post.id);
    println!("Judul: {}", post.title);
    println!("Isi: {}", post.body);

    Ok(())
}
