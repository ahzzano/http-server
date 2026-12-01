use std::collections::HashMap;

use tokio::{
    io::{self, AsyncReadExt, BufReader},
    net::TcpStream,
};

use crate::http::HttpParseError::{InvalidContentSize, MalformedRequestLine, UnknownMethod};

pub enum HttpStatus {
    Ok,                  // 200
    Created,             // 201
    Accepted,            // 202
    NonAuthoritative,    // 203
    NoContent,           // 204
    BadRequest,          // 400
    Unauthorized,        // 401
    Forbidden,           // 403
    NotFound,            // 404
    Conflict,            // 409
    InternalServerError, // 500
    NotImplemented,      // 501
    BadGateway,          // 502
    ServiceUnavailable,  // 503
    GatewayTimeout,      // 504
    NetworkTimeout,      // 599
}

impl HttpStatus {
    pub fn reason(&self) -> &'static str {
        match self {
            HttpStatus::Ok => "OK",
            HttpStatus::Created => "Created",
            HttpStatus::Accepted => "Accepted",
            HttpStatus::NonAuthoritative => "Non Authoritative",
            HttpStatus::NoContent => "No Content",
            HttpStatus::BadRequest => "Bad Request",
            HttpStatus::Unauthorized => "Unauthorized",
            HttpStatus::Forbidden => "Forbidden",
            HttpStatus::NotFound => "Not Found",
            HttpStatus::Conflict => "Conflict",
            HttpStatus::InternalServerError => "Internal Server Error",
            HttpStatus::NotImplemented => "Not Implemented",
            HttpStatus::BadGateway => "Bad Gateway",
            HttpStatus::ServiceUnavailable => "Service Unavailable",
            HttpStatus::GatewayTimeout => "Gateway Timeout",
            HttpStatus::NetworkTimeout => "Network Timeout",
        }
    }
}
impl From<&HttpStatus> for String {
    fn from(value: &HttpStatus) -> Self {
        let code: u16 = value.into();
        format!("{} {}", code, value.reason())
    }
}

impl From<&HttpStatus> for u16 {
    fn from(value: &HttpStatus) -> Self {
        match value {
            HttpStatus::Ok => 200,
            HttpStatus::Created => 201,
            HttpStatus::Accepted => 202,
            HttpStatus::NonAuthoritative => 203,
            HttpStatus::NoContent => 204,
            HttpStatus::BadRequest => 400,
            HttpStatus::Unauthorized => 401,
            HttpStatus::Forbidden => 403,
            HttpStatus::NotFound => 404,
            HttpStatus::Conflict => 409,
            HttpStatus::InternalServerError => 500,
            HttpStatus::NotImplemented => 501,
            HttpStatus::BadGateway => 502,
            HttpStatus::ServiceUnavailable => 503,
            HttpStatus::GatewayTimeout => 504,
            HttpStatus::NetworkTimeout => 599,
        }
    }
}

pub enum ContentType {
    Text(TextType),
    Application(ApplicationType),
    Image(String),
    Audio,
    Video,
}

impl ContentType {
    fn into_str(&self) -> String {
        match self {
            ContentType::Text(text_type) => format!("text/{}", text_type.into_str()),
            ContentType::Application(application_type) => {
                format!("application/{}", application_type.into_str())
            }
            ContentType::Image(file_ext) => format!("image/{}", file_ext),
            ContentType::Audio => "audio/mpeg".to_owned(),
            ContentType::Video => "video/mp4".to_owned(),
        }
    }
}

pub enum TextType {
    Plain,
    HTML,
    CSS,
    Javascript,
    CSV,
}

impl TextType {
    fn into_str(self: &TextType) -> &str {
        match self {
            TextType::Plain => "plain",
            TextType::HTML => "html",
            TextType::CSS => "css",
            TextType::Javascript => "javascript",
            TextType::CSV => "csv",
        }
    }
}

pub enum ApplicationType {
    JSON,
    XML,
    HTMLForm,
    FormData,
    OctetStream,
    PDF,
    ZIP,
}

impl ApplicationType {
    pub fn into_str(self: &ApplicationType) -> &str {
        match self {
            ApplicationType::JSON => "json",
            ApplicationType::XML => "xml",
            ApplicationType::HTMLForm => "x-www-form-urlencoded",
            ApplicationType::FormData => "form-data",
            ApplicationType::OctetStream => "octet-stream",
            ApplicationType::PDF => "pdf",
            ApplicationType::ZIP => "zip",
        }
    }
}

pub struct Response<'a> {
    status_code: HttpStatus,
    content_type: ContentType,
    body: &'a str,
}

impl<'a> Response<'a> {
    pub fn as_bytes(&'a self) -> Vec<u8> {
        let status_code: String = (&self.status_code).into();
        format!(
            "HTTP/1.1 {}\r\n\
            Content-Type: {}\r\n\
            Content-Length: {}\r\n\
            Connection: close\r\n\
            \r\n{}",
            status_code,
            self.content_type.into_str(),
            self.body.len(),
            self.body
        )
        .into_bytes()
    }

    pub fn builder() -> ResponseBuilder<'a> {
        ResponseBuilder::default()
    }
}

#[derive(Default)]
pub struct ResponseBuilder<'a> {
    status_code: Option<HttpStatus>,
    body: Option<&'a str>,
    content_type: Option<ContentType>,
}

impl<'a> ResponseBuilder<'a> {
    pub fn status_code(mut self, code: HttpStatus) -> Self {
        self.status_code = Some(code);
        self
    }

    pub fn body(mut self, body: &'a str) -> Self {
        self.body = Some(body);
        self
    }

    pub fn content_type(mut self, content_type: ContentType) -> Self {
        self.content_type = Some(content_type);
        self
    }

    pub fn to_response(self) -> Response<'a> {
        Response {
            status_code: self.status_code.unwrap_or(HttpStatus::Accepted),
            body: self.body.unwrap_or(""),
            content_type: self
                .content_type
                .unwrap_or(ContentType::Text(TextType::Plain)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

impl TryFrom<String> for HttpMethod {
    type Error = HttpParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_uppercase().as_str() {
            "GET" => Ok(HttpMethod::GET),
            "POST" => Ok(HttpMethod::POST),
            "PUT" => Ok(HttpMethod::PUT),
            "PATCH" => Ok(HttpMethod::PATCH),
            "DELETE" => Ok(HttpMethod::DELETE),
            _ => Err(UnknownMethod),
        }
    }
}

#[derive(Debug)]
pub enum HttpParseError {
    NoParams(String),
    UnknownMethod,
    MalformedRequestLine,
    NoContentLength,
    InvalidContentSize,
    SizeTooBig,
    ReadError(io::Error),
}

#[derive(Debug)]
pub struct Request {
    method: HttpMethod,
    path: String,
    query: HashMap<String, String>,
    http_version: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl Request {
    pub fn method(&self) -> &HttpMethod {
        &self.method
    }

    pub fn body(&self) -> &Vec<u8> {
        &self.body
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn http_version(&self) -> &String {
        &self.http_version
    }

    pub fn get_query_param(&self, key: &String) -> Option<&String> {
        self.query.get(key)
    }

    pub fn get_header(&self, key: &String) -> Option<&String> {
        self.headers.get(key)
    }

    pub async fn parse(
        header: String,
        reader: &mut BufReader<&mut TcpStream>,
    ) -> Result<Self, HttpParseError> {
        let (http_request, header_string) =
            header.split_once("\r\n").ok_or(MalformedRequestLine)?;

        let (method, rest) = http_request.split_once(' ').ok_or(MalformedRequestLine)?;
        let (target, http_version) = rest.split_once(' ').ok_or(MalformedRequestLine)?;

        println!("{header}");

        let (path, query) = match target.split_once("?") {
            Some((p, q)) => (
                String::from(p),
                q.split("&")
                    .filter_map(|s| s.split_once("="))
                    .map(|(k, v)| (String::from(k), String::from(v)))
                    .collect(),
            ),
            None => (String::from(target), HashMap::new()),
        };

        let headers: HashMap<String, String> = header_string
            .split("\r\n")
            .filter_map(|l| l.split_once(":"))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim()))
            .map(|(k, v)| (k, String::from(v)))
            .collect();

        if !headers.contains_key("content-length") {
            return Ok(Self {
                body: Vec::new(),
                method: HttpMethod::try_from(method.to_string()).unwrap(),
                path,
                http_version: http_version.to_string(),
                headers,
                query,
            });
        }

        let length = headers
            .get("content-length")
            .ok_or(HttpParseError::NoContentLength)?
            .parse()
            .map_err(|_| InvalidContentSize)?;

        let mut buffer: Vec<u8> = vec![0; length];
        let _ = reader.read_exact(&mut buffer).await;

        Ok(Self {
            body: buffer,
            method: HttpMethod::try_from(method.to_string()).unwrap(),
            path,
            http_version: http_version.to_string(),
            headers,
            query,
        })
    }
}
