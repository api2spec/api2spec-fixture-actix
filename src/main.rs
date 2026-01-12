use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct HealthStatus {
    status: String,
    version: String,
}

#[derive(Serialize, Deserialize)]
struct User {
    id: i32,
    name: String,
    email: String,
}

#[derive(Serialize, Deserialize)]
struct Post {
    id: i32,
    user_id: i32,
    title: String,
    body: String,
}

async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthStatus {
        status: "ok".to_string(),
        version: "0.1.0".to_string(),
    })
}

async fn ready() -> impl Responder {
    HttpResponse::Ok().json(HealthStatus {
        status: "ready".to_string(),
        version: "0.1.0".to_string(),
    })
}

async fn list_users() -> impl Responder {
    let users = vec![
        User { id: 1, name: "Alice".to_string(), email: "alice@example.com".to_string() },
        User { id: 2, name: "Bob".to_string(), email: "bob@example.com".to_string() },
    ];
    HttpResponse::Ok().json(users)
}

async fn get_user(path: web::Path<i32>) -> impl Responder {
    let id = path.into_inner();
    HttpResponse::Ok().json(User {
        id,
        name: "Sample User".to_string(),
        email: "user@example.com".to_string(),
    })
}

async fn create_user(user: web::Json<User>) -> impl Responder {
    let mut new_user = user.into_inner();
    new_user.id = 1;
    HttpResponse::Created().json(new_user)
}

async fn update_user(path: web::Path<i32>, user: web::Json<User>) -> impl Responder {
    let id = path.into_inner();
    let mut updated = user.into_inner();
    updated.id = id;
    HttpResponse::Ok().json(updated)
}

async fn delete_user(_path: web::Path<i32>) -> impl Responder {
    HttpResponse::NoContent().finish()
}

async fn get_user_posts(path: web::Path<i32>) -> impl Responder {
    let user_id = path.into_inner();
    let posts = vec![Post {
        id: 1,
        user_id,
        title: "User Post".to_string(),
        body: "Content".to_string(),
    }];
    HttpResponse::Ok().json(posts)
}

async fn list_posts() -> impl Responder {
    let posts = vec![
        Post { id: 1, user_id: 1, title: "First Post".to_string(), body: "Hello world".to_string() },
        Post { id: 2, user_id: 1, title: "Second Post".to_string(), body: "Another post".to_string() },
    ];
    HttpResponse::Ok().json(posts)
}

async fn get_post(path: web::Path<i32>) -> impl Responder {
    let id = path.into_inner();
    HttpResponse::Ok().json(Post {
        id,
        user_id: 1,
        title: "Sample Post".to_string(),
        body: "Post body".to_string(),
    })
}

async fn create_post(post: web::Json<Post>) -> impl Responder {
    let mut new_post = post.into_inner();
    new_post.id = 1;
    HttpResponse::Created().json(new_post)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting server on port 8080...");
    HttpServer::new(|| {
        App::new()
            .route("/health", web::get().to(health))
            .route("/health/ready", web::get().to(ready))
            .route("/users", web::get().to(list_users))
            .route("/users", web::post().to(create_user))
            .route("/users/{id}", web::get().to(get_user))
            .route("/users/{id}", web::put().to(update_user))
            .route("/users/{id}", web::delete().to(delete_user))
            .route("/users/{id}/posts", web::get().to(get_user_posts))
            .route("/posts", web::get().to(list_posts))
            .route("/posts", web::post().to(create_post))
            .route("/posts/{id}", web::get().to(get_post))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
