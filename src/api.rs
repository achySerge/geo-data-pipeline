use actix_web::{get, App, HttpServer, Responder};

#[get("/area")]
async fn area() -> impl Responder {
    let surface = crate::analysis::compute_area();
    format!("Surface calculée: {} unités²", surface)
}

pub async fn run_server() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(area))
        .bind("127.0.0.1:8080")?
        .run()
        .await
}
