use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

// Structure d'une tâche
#[derive(Serialize, Deserialize, Clone)]
struct Task {
    id: usize,
    title: String,
    completed: bool,
}

// État global (liste des tâches)
struct AppState {
    tasks: Mutex<Vec<Task>>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = web::Data::new(AppState {
        tasks: Mutex::new(vec![]),
    });

    println!("Serveur REST lancé sur http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .route("/tasks", web::get().to(get_tasks))
            .route("/tasks", web::post().to(create_task))
            .route("/tasks/{id}", web::put().to(update_task))
            .route("/tasks/{id}", web::delete().to(delete_task))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

// GET /tasks
async fn get_tasks(data: web::Data<AppState>) -> impl Responder {
    let tasks = data.tasks.lock().unwrap();
    HttpResponse::Ok().json(&*tasks)
}

// POST /tasks
async fn create_task(task: web::Json<Task>, data: web::Data<AppState>) -> impl Responder {
    let mut tasks = data.tasks.lock().unwrap();
    let mut new_task = task.into_inner();
    new_task.id = tasks.len() + 1;
    tasks.push(new_task.clone());
    HttpResponse::Ok().json(new_task)
}

// PUT /tasks/{id}
async fn update_task(path: web::Path<usize>, task: web::Json<Task>, data: web::Data<AppState>) -> impl Responder {
    let id = path.into_inner();
    let mut tasks = data.tasks.lock().unwrap();

    if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
        t.title = task.title.clone();
        t.completed = task.completed;
        HttpResponse::Ok().json(t.clone())
    } else {
        HttpResponse::NotFound().body("Tâche non trouvée")
    }
}

// DELETE /tasks/{id}
async fn delete_task(path: web::Path<usize>, data: web::Data<AppState>) -> impl Responder {
    let id = path.into_inner();
    let mut tasks = data.tasks.lock().unwrap();

    if let Some(pos) = tasks.iter().position(|t| t.id == id) {
        tasks.remove(pos);
        HttpResponse::Ok().body("Tâche supprimée")
    } else {
        HttpResponse::NotFound().body("Tâche non trouvée")
    }
}
