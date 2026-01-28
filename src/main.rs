use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct HealthStatus {
    status: String,
    version: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
struct User {
    id: i32,
    name: String,
    email: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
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

/// Configure the application routes.
/// This is extracted into a separate function to enable testing.
fn configure_app(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health))
        .route("/health/ready", web::get().to(ready))
        .route("/users", web::get().to(list_users))
        .route("/users", web::post().to(create_user))
        .route("/users/{id}", web::get().to(get_user))
        .route("/users/{id}", web::put().to(update_user))
        .route("/users/{id}", web::delete().to(delete_user))
        .route("/users/{id}/posts", web::get().to(get_user_posts))
        .route("/posts", web::get().to(list_posts))
        .route("/posts", web::post().to(create_post))
        .route("/posts/{id}", web::get().to(get_post));
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting server on port 3000...");
    HttpServer::new(|| {
        App::new().configure(configure_app)
    })
    .bind("0.0.0.0:3000")?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{http::StatusCode, test, App};

    // ============================================================================
    // Health Endpoint Tests
    // ============================================================================

    #[actix_rt::test]
    async fn test_health_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/health").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: HealthStatus = test::read_body_json(resp).await;
        assert_eq!(body.status, "ok");
        assert_eq!(body.version, "0.1.0");
    }

    #[actix_rt::test]
    async fn test_health_ready_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/health/ready").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: HealthStatus = test::read_body_json(resp).await;
        assert_eq!(body.status, "ready");
        assert_eq!(body.version, "0.1.0");
    }

    // ============================================================================
    // Users Endpoint Tests - Success Cases
    // ============================================================================

    #[actix_rt::test]
    async fn test_list_users_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/users").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: Vec<User> = test::read_body_json(resp).await;
        assert_eq!(body.len(), 2);
        assert_eq!(body[0].name, "Alice");
        assert_eq!(body[1].name, "Bob");
    }

    #[actix_rt::test]
    async fn test_get_user_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/users/42").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: User = test::read_body_json(resp).await;
        assert_eq!(body.id, 42);
        assert_eq!(body.name, "Sample User");
        assert_eq!(body.email, "user@example.com");
    }

    #[actix_rt::test]
    async fn test_create_user_returns_created() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let new_user = User {
            id: 0,
            name: "Charlie".to_string(),
            email: "charlie@example.com".to_string(),
        };
        let req = test::TestRequest::post()
            .uri("/users")
            .set_json(&new_user)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::CREATED);

        let body: User = test::read_body_json(resp).await;
        assert_eq!(body.id, 1); // ID is set by server
        assert_eq!(body.name, "Charlie");
        assert_eq!(body.email, "charlie@example.com");
    }

    #[actix_rt::test]
    async fn test_update_user_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let updated_user = User {
            id: 0, // Will be replaced by path parameter
            name: "Updated Name".to_string(),
            email: "updated@example.com".to_string(),
        };
        let req = test::TestRequest::put()
            .uri("/users/5")
            .set_json(&updated_user)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: User = test::read_body_json(resp).await;
        assert_eq!(body.id, 5); // ID from path
        assert_eq!(body.name, "Updated Name");
        assert_eq!(body.email, "updated@example.com");
    }

    #[actix_rt::test]
    async fn test_delete_user_returns_no_content() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::delete().uri("/users/1").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::NO_CONTENT);
    }

    #[actix_rt::test]
    async fn test_get_user_posts_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/users/7/posts").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: Vec<Post> = test::read_body_json(resp).await;
        assert_eq!(body.len(), 1);
        assert_eq!(body[0].user_id, 7);
        assert_eq!(body[0].title, "User Post");
    }

    // ============================================================================
    // Users Endpoint Tests - Error Cases
    // ============================================================================

    #[actix_rt::test]
    async fn test_get_user_with_invalid_id_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/users/invalid").to_request();
        let resp = test::call_service(&app, req).await;

        // actix-web returns 404 when path extraction fails for invalid type
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[actix_rt::test]
    async fn test_create_user_with_invalid_json_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::post()
            .uri("/users")
            .insert_header(("content-type", "application/json"))
            .set_payload(r#"{"invalid": "json"}"#)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_create_user_with_malformed_json_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::post()
            .uri("/users")
            .insert_header(("content-type", "application/json"))
            .set_payload(r#"{not valid json"#)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_update_user_with_invalid_json_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::put()
            .uri("/users/1")
            .insert_header(("content-type", "application/json"))
            .set_payload(r#"{"missing": "fields"}"#)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_update_user_with_malformed_json_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::put()
            .uri("/users/1")
            .insert_header(("content-type", "application/json"))
            .set_payload(r#"{not valid json at all"#)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_update_user_with_empty_body_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::put()
            .uri("/users/1")
            .insert_header(("content-type", "application/json"))
            .set_payload("")
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_get_user_with_uuid_format_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        // UUID format should fail since the endpoint expects an integer
        let req = test::TestRequest::get()
            .uri("/users/550e8400-e29b-41d4-a716-446655440000")
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[actix_rt::test]
    async fn test_delete_user_with_invalid_id_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::delete().uri("/users/invalid").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    // ============================================================================
    // Posts Endpoint Tests - Success Cases
    // ============================================================================

    #[actix_rt::test]
    async fn test_list_posts_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/posts").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: Vec<Post> = test::read_body_json(resp).await;
        assert_eq!(body.len(), 2);
        assert_eq!(body[0].title, "First Post");
        assert_eq!(body[1].title, "Second Post");
    }

    #[actix_rt::test]
    async fn test_get_post_returns_ok() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/posts/99").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        let body: Post = test::read_body_json(resp).await;
        assert_eq!(body.id, 99);
        assert_eq!(body.title, "Sample Post");
        assert_eq!(body.body, "Post body");
    }

    #[actix_rt::test]
    async fn test_create_post_returns_created() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let new_post = Post {
            id: 0,
            user_id: 3,
            title: "New Post".to_string(),
            body: "Post content here".to_string(),
        };
        let req = test::TestRequest::post()
            .uri("/posts")
            .set_json(&new_post)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::CREATED);

        let body: Post = test::read_body_json(resp).await;
        assert_eq!(body.id, 1); // ID is set by server
        assert_eq!(body.user_id, 3);
        assert_eq!(body.title, "New Post");
        assert_eq!(body.body, "Post content here");
    }

    // ============================================================================
    // Posts Endpoint Tests - Error Cases
    // ============================================================================

    #[actix_rt::test]
    async fn test_get_post_with_invalid_id_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/posts/invalid").to_request();
        let resp = test::call_service(&app, req).await;

        // actix-web returns 404 when path extraction fails for invalid type
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[actix_rt::test]
    async fn test_create_post_with_invalid_json_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::post()
            .uri("/posts")
            .insert_header(("content-type", "application/json"))
            .set_payload(r#"{"partial": "data"}"#)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_create_post_with_empty_body_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::post()
            .uri("/posts")
            .insert_header(("content-type", "application/json"))
            .set_payload("")
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_create_post_with_malformed_json_returns_bad_request() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::post()
            .uri("/posts")
            .insert_header(("content-type", "application/json"))
            .set_payload(r#"{broken json syntax"#)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_rt::test]
    async fn test_get_post_with_uuid_format_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        // UUID format should fail since the endpoint expects an integer
        let req = test::TestRequest::get()
            .uri("/posts/550e8400-e29b-41d4-a716-446655440000")
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    // ============================================================================
    // Route Not Found Tests
    // ============================================================================

    #[actix_rt::test]
    async fn test_nonexistent_route_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        let req = test::TestRequest::get().uri("/nonexistent").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[actix_rt::test]
    async fn test_wrong_method_returns_not_found() {
        let app = test::init_service(App::new().configure(configure_app)).await;
        // DELETE is not allowed on /posts
        let req = test::TestRequest::delete().uri("/posts/1").to_request();
        let resp = test::call_service(&app, req).await;

        // actix-web returns 404 for routes that exist but method not allowed
        // when using .route() syntax (vs .resource())
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }
}
