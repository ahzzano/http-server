use std::convert::Infallible;

use http_server::http::ApplicationType;
use http_server::http::ContentType;
use http_server::http::HttpStatus;
use http_server::http::Request;
use http_server::http::Response;
use http_server::http::TextType;
use http_server::router::IntoResponse;
use http_server::router::Router;
use http_server::server::Server;
use http_server::server::ServerConfig;
use serde::Deserialize;

#[derive(serde::Serialize, Deserialize, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[tokio::main]
async fn main() {
    let server_config = ServerConfig {
        host: String::from("127.0.0.1:6370"),
    };

    let mut router = Router::new();
    router.get("/", index);
    router.get("/point", point1);

    let http_server = Server::new(&server_config, router);

    http_server.run().await;
}

fn index(_request: Request) -> Result<Response, Infallible> {
    Ok(Response::builder()
        .body(String::from("Hello World!"))
        .status_code(HttpStatus::Ok)
        .content_type(ContentType::Text(TextType::HTML))
        .to_response())
}

enum ApiError {
    JsonError(serde_json::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        Response::builder()
            .body(String::from("lmao"))
            .status_code(HttpStatus::InternalServerError)
            .to_response()
    }
}

fn point1(_request: Request) -> Result<Response, ApiError> {
    let point = Point { x: 1, y: 10 };
    let json = serde_json::to_string(&point).map_err(ApiError::JsonError)?;
    let response = Response::builder()
        .body(json)
        .status_code(HttpStatus::Ok)
        .content_type(ContentType::Application(ApplicationType::JSON))
        .to_response();

    Ok(response)
}
