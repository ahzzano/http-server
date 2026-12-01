use tokio::{
    io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

use crate::{
    ServerError::IOError,
    http::{HttpParseError, Request, Response},
    router::Router,
};

pub mod http;
pub mod router;

pub struct ServerConfig {
    pub host: String,
}

pub struct Server<'a> {
    config: &'a ServerConfig,
    router: Router<'a>,
}

#[derive(Debug)]
pub enum ServerError {
    IOError(io::Error),
    ParseError(HttpParseError),
}

impl From<io::Error> for ServerError {
    fn from(value: io::Error) -> Self {
        IOError(value)
    }
}

impl<'a> Server<'a> {
    pub fn new(config: &'a ServerConfig, router: Router<'a>) -> Self {
        Server { config, router }
    }

    pub async fn run(&self) {
        let host = &self.config.host;
        let listener = TcpListener::bind(host).await.unwrap();

        loop {
            if let Ok((mut socket, _)) = listener.accept().await {
                let data = self.read_sock(&mut socket).await;

                let response = match data {
                    Ok(request) => self.process(request).await,
                    Err(e) => {
                        println!("{e:?}");
                        None
                    }
                };

                if let Some(response) = response {
                    let res = socket.write_all(response.as_bytes().as_slice()).await;
                    if let Err(e) = res {
                        println!("Error: {e:?}");
                    }
                }
            }
        }
    }

    pub async fn process(&self, request: Request) -> Option<Response<'_>> {
        // TODOS:
        // - Add middleware here

        let response = self.router.route(request);
        Some(response)
    }

    pub async fn read_sock(&self, socket: &mut TcpStream) -> Result<Request, ServerError> {
        let mut reader = BufReader::new(socket);
        let mut header = Vec::new();

        loop {
            let mut line = String::new();
            let bytes_read = reader.read_line(&mut line).await?;

            if bytes_read == 0 {
                break;
            }

            if line == "\r\n" {
                break;
            }

            header.push(line);
        }

        let request = Request::parse(header.join(""), &mut reader)
            .await
            .map_err(|e| ServerError::ParseError(e))?;

        Ok(request)
    }

    pub async fn respond(&self) {}
}
