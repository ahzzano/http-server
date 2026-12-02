use std::convert::Infallible;

use http_server::core::Service;
use http_server::http::Response;
use http_server::middleware::ratelimiter::RateLimiter;
use http_server::router::Router;
use http_server::server::Server;
use http_server::server::ServerConfig;
use http_server::service::ServiceBuilder;

pub struct IndexService;

impl Service for IndexService {
    type Error = Infallible;

    async fn call(
        &self,
        _req: http_server::http::Request,
    ) -> Result<http_server::http::Response, Self::Error> {
        Ok(Response::builder()
            .body("Hello world".to_owned())
            .to_response())
    }
}

#[tokio::main]
async fn main() {
    let server_config = ServerConfig {
        host: String::from("127.0.0.1:6370"),
    };

    let mut router = Router::default();

    let svc = ServiceBuilder::new()
        .layer(RateLimiter::new(2.0, 1.0))
        .service(IndexService);

    router.get("/", svc);

    let http_server = Server::new(&server_config, router);

    http_server.run().await;
}
