use std::{sync::Arc, time::Duration};

use tokio::{
    io::{self, AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    sync::Semaphore,
};

use crate::{
    http::{HttpParseError, Request, Response},
    router::Router,
    server::ServerError::IOError,
};
pub struct ServerConfig {
    pub host: String,
    pub max_connections: usize,
    pub max_timeout: Duration,
}

pub struct Server {
    config: ServerConfig,
    router: Router,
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

impl<'a> Server {
    pub fn new(config: ServerConfig, router: Router) -> Self {
        Server { config, router }
    }

    pub async fn run(self) -> Result<(), ServerError> {
        let host = &self.config.host;
        let listener = TcpListener::bind(host).await?;

        let server = Arc::new(self);

        let semaphore = Arc::new(Semaphore::new(server.config.max_connections));

        loop {
            let permit = Arc::clone(&semaphore).acquire_owned().await.unwrap();
            let (socket, _) = match listener.accept().await {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("Accept Error {e:?}");
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    continue;
                }
            };
            let _ = socket.set_nodelay(true);

            let server = server.clone();

            tokio::spawn(async move {
                let _permit = permit;
                let mut socket = socket;

                let (reader, mut writer) = socket.split();
                let mut reader = BufReader::new(reader);
                let idle = tokio::time::sleep(server.config.max_timeout);
                tokio::pin!(idle);

                'task: loop {
                    let data = tokio::select! {
                        r = server.read_sock(&mut reader) => r,
                        _ = &mut idle => break 'task,
                    };
                    idle.as_mut()
                        .reset(tokio::time::Instant::now() + server.config.max_timeout);

                    let mut keep_alive = true;

                    let response = match data {
                        Ok(Some(req)) => {
                            keep_alive = !req
                                .get_header(&"Connection".to_string())
                                .is_some_and(|v| v.eq_ignore_ascii_case("close"));

                            server.process(req).await
                        }
                        Ok(None) => break 'task,
                        Err(ServerError::IOError(e))
                            if matches!(
                                e.kind(),
                                io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
                            ) =>
                        {
                            break 'task;
                        }
                        Err(e) => {
                            eprintln!("{e:?}");
                            break 'task;
                        }
                    };

                    if let Some(response) = response {
                        let res = writer.write_all(response.as_bytes().as_slice()).await;
                        if let Err(e) = res {
                            println!("Error: {e:?}");
                            break 'task;
                        }
                    } else {
                        break 'task;
                    }

                    if !keep_alive {
                        break 'task;
                    }
                }
            });
        }
    }

    pub async fn process(&self, request: Request) -> Option<Response> {
        let response = self.router.route(request).await;
        Some(response)
    }

    pub async fn read_sock<R>(&self, reader: &mut R) -> Result<Option<Request>, ServerError>
    where
        R: AsyncBufRead + Unpin,
    {
        let mut header = Vec::new();

        loop {
            let mut line = String::new();
            let bytes_read = reader.read_line(&mut line).await?;

            if bytes_read == 0 {
                if header.is_empty() {
                    return Ok(None);
                }
                break;
            }

            if line == "\r\n" {
                break;
            }

            header.push(line);
        }

        let request = Request::parse(header.join(""), reader)
            .await
            .map_err(ServerError::ParseError)?;

        Ok(Some(request))
    }

    pub async fn respond(&self) {}
}
