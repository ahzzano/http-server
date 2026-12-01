use tokio::{
    io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

use crate::{
    ServerError::IOError,
    http::{Request, Response},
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
                    Ok(data) => self.process(data).await,
                    Err(_) => None,
                };

                if let Some(response) = response {
                    let res = socket.write_all(&response.as_bytes().as_slice()).await;
                    if let Err(e) = res {
                        println!("Error: {e:?}");
                    }
                }
            }
        }
    }

    pub async fn process(&self, data: String) -> Option<Response<'_>> {
        let request = Request::parse(data);

        // TODOS:
        // - Add middleware here

        if let Ok(req) = request {
            let response = self.router.route(req);
            Some(response)
        } else {
            None
        }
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
