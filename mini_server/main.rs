use actix_web::{get, App, HttpServer, Responder};

#[get("/")]
async fn index() -> impl Responder {
    "Bienvenue sur mon mini serveur web en Rust !"
}

#[get("/hello/{name}")]
async fn hello(name: actix_web::web::Path<String>) -> impl Responder {
    format!("Bonjour, {} !", name)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("Serveur lancé sur http://127.0.0.1:8080");
    
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(hello)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
