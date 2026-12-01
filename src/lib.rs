use tokio::{
    io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

use crate::{
    ServerError::IOError,
    http::{ContentType, HttpRequest, HttpStatus, Response, TextType},
};

pub mod http;

pub struct ServerConfig {
    pub host: String,
}

pub struct Server<'a> {
    config: &'a ServerConfig,
}

#[derive(Debug)]
pub enum ServerError {
    IOError(io::Error),
}

impl From<io::Error> for ServerError {
    fn from(value: io::Error) -> Self {
        IOError(value)
    }
}

impl<'a> Server<'a> {
    pub fn new(config: &'a ServerConfig) -> Self {
        Server { config }
    }

    pub async fn run(&self) {
        let host = &self.config.host;
        let listener = TcpListener::bind(host).await.unwrap();

        loop {
            if let Ok((mut socket, _)) = listener.accept().await {
                let data = self.read_sock(&mut socket).await;
                let response = match data {
                    Ok(data) => self.process(data).await,
                    Err(_) => None,
                };

                if let Some(response) = response {
                    let _ = socket.write_all(&response.as_bytes().as_slice()).await;
                }
            }
        }
    }

    pub async fn process(&self, data: String) -> Option<Response<'_>> {
        let _request = HttpRequest::parse(data);

        // TODOS:
        // - Add middleware here
        // - map to route from here

        let body = "Hello World!";
        let res = Response::builder()
            .status_code(HttpStatus::Ok)
            .body(body)
            .content_type(ContentType::Text(TextType::HTML))
            .to_response();

        Some(res)
    }

    pub async fn read_sock(&self, socket: &mut TcpStream) -> Result<String, ServerError> {
        let mut reader = BufReader::new(socket);
        let mut request = Vec::new();

        loop {
            let mut line = String::new();
            let bytes_read = reader.read_line(&mut line).await?;

            if bytes_read == 0 {
                break;
            }

            if line == "\r\n" {
                break;
            }

            request.push(line);
        }

        Ok(request.join(""))
    }

    pub async fn respond(&self) {}
}
