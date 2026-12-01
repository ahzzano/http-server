use http_server::Server;
use http_server::ServerConfig;

#[tokio::main]
async fn main() {
    let server_config = ServerConfig {
        host: String::from("127.0.0.1:6379"),
    };
    let http_server = Server::new(&server_config);

    http_server.run().await;
}
