use std::{collections::HashMap, convert::Infallible};

use crate::core::Handler;
use crate::http::{HttpMethod, HttpStatus, Request, Response};

pub trait IntoResponse {
    fn into_response(self) -> Response;
}

impl IntoResponse for Infallible {
    fn into_response(self) -> Response {
        match self {}
    }
}

type CompleteHandler = dyn Fn(Request) -> Response;
#[derive(Default)]
pub struct Router {
    routes: HashMap<(HttpMethod, String), Box<CompleteHandler>>,
}

impl Router {
    pub fn new() -> Self {
        Router {
            routes: HashMap::new(),
        }
    }

    fn insert<E: IntoResponse + 'static>(
        &mut self,
        route: &str,
        method: HttpMethod,
        handler: Handler<E>,
    ) {
        let handler: Box<CompleteHandler> = Box::new(move |req| match handler(req) {
            Ok(resp) => resp,
            Err(e) => e.into_response(),
        });
        self.routes.insert((method, route.to_owned()), handler);
    }

    pub fn get<E: IntoResponse + 'static>(&mut self, route: &str, handler: Handler<E>) {
        self.insert(route, HttpMethod::GET, handler);
    }

    pub fn patch<E: IntoResponse + 'static>(&mut self, route: &str, handler: Handler<E>) {
        self.insert(route, HttpMethod::PATCH, handler);
    }

    pub fn post<E: IntoResponse + 'static>(&mut self, route: &str, handler: Handler<E>) {
        self.insert(route, HttpMethod::POST, handler);
    }

    pub fn put<E: IntoResponse + 'static>(&mut self, route: &str, handler: Handler<E>) {
        self.insert(route, HttpMethod::PUT, handler);
    }

    pub fn delete<E: IntoResponse + 'static>(&mut self, route: &str, handler: Handler<E>) {
        self.insert(route, HttpMethod::DELETE, handler);
    }

    pub fn route(&self, request: Request) -> Response {
        let key = (*request.method(), request.path().to_owned());

        let route = self.routes.get(&key);

        match route {
            Some(handler) => handler(request),
            None => Response::builder()
                .status_code(HttpStatus::NotFound)
                .to_response(),
        }
    }
}
