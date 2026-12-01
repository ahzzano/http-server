use http_server::Server;
use http_server::ServerConfig;
use http_server::http::ContentType;
use http_server::http::HttpStatus;
use http_server::http::Request;
use http_server::http::Response;
use http_server::http::TextType;
use http_server::router::IntoResponse;
use http_server::router::Router;

#[tokio::main]
async fn main() {
    let server_config = ServerConfig {
        host: String::from("127.0.0.1:6379"),
    };

    let mut router = Router::new();
    router.get("/", index);

    let http_server = Server::new(&server_config, router);

    http_server.run().await;
}

struct Never {}

impl IntoResponse for Never {
    fn into_response(self) -> Response<'static> {
        Response::builder()
            .body("Hello World!")
            .status_code(HttpStatus::Ok)
            .content_type(ContentType::Text(TextType::HTML))
            .to_response()
    }
}

fn index(_request: Request) -> Result<Response<'static>, Never> {
    Ok(Response::builder()
        .body("Hello World!")
        .status_code(HttpStatus::Ok)
        .content_type(ContentType::Text(TextType::HTML))
        .to_response())
}
