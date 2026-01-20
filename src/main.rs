mod analysis;
mod api;
mod ingestion;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Lancement du pipeline géoscientifique en Rust...");
    api::run_server().await
}
