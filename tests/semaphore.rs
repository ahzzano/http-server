use std::{convert::Infallible, time::Duration};

use http_server::{
    core::Service,
    http::Response,
    router::Router,
    server::{Server, ServerConfig},
    service::ServiceBuilder,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};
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

fn setup_server() -> Server {
    let mut router = Router::default();
    let index = ServiceBuilder::new().service(IndexService);

    router.get("/", index);

    let server = Server::new(
        ServerConfig {
            host: String::from("127.0.0.1:6370"),
            max_connections: 2,
            max_timeout: Duration::from_secs(10),
        },
        router,
    );

    server
}

#[tokio::test]
async fn caps_concurrent_connections() {
    tokio::spawn(setup_server().run());
    tokio::time::sleep(Duration::from_millis(50)).await; // let it bind

    let addr = "127.0.0.1:6370";

    let idle1 = TcpStream::connect(addr).await.unwrap();
    let _idle2 = TcpStream::connect(addr).await.unwrap();

    let mut third = TcpStream::connect(addr).await.unwrap(); // connects (kernel backlog)
    third.write_all(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();

    let mut buf = [0u8; 64];

    assert!(
        timeout(Duration::from_millis(300), third.read(&mut buf))
            .await
            .is_err()
    );

    drop(idle1);
    let n = timeout(Duration::from_secs(2), third.read(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert!(n > 0);
}
