use http_server::http::ContentType;
use http_server::http::HttpRequest;
use http_server::http::HttpStatus;
use http_server::http::Response;
use http_server::http::TextType;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();

    loop {
        if let Ok((mut socket, _)) = listener.accept().await {
            let req_string = get_request(&mut socket).await;
            let req = HttpRequest::parse(req_string).unwrap();

            println!("{req:?}");

            process(&mut socket).await;
        }
    }
}

async fn get_request(socket: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut reader = BufReader::new(socket);

    loop {
        let bytes = reader.read_until(b'\n', &mut buf).await.unwrap();

        if bytes == 0 {
            break;
        }

        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }

    String::from_utf8(buf).unwrap_or_default()
}

async fn process(socket: &mut TcpStream) {
    let body = "Hello World!";
    let resp = Response::builder()
        .status_code(HttpStatus::Ok)
        .body(body)
        .content_type(ContentType::Text(TextType::HTML))
        .to_response()
        .as_bytes();

    let _ = socket.write_all(resp.as_slice()).await;
}
