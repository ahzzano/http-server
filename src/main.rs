use std::convert::Infallible;
use std::time::Duration;

use http_server::core::Service;
use http_server::http::Response;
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
        max_connections: 1000,
        max_timeout: Duration::from_secs(2),
    };

    let mut router = Router::default();

    let svc = ServiceBuilder::new().service(IndexService);

    router.get("/", svc);

    let http_server = Server::new(server_config, router);

    let _ = http_server.run().await;
}
