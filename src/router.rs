use std::{collections::HashMap, convert::Infallible};

use crate::core::Service;
use crate::http::{HttpMethod, HttpStatus, Request, Response};

pub trait IntoResponse {
    fn into_response(self) -> Response;
}

impl IntoResponse for Infallible {
    fn into_response(self) -> Response {
        match self {}
    }
}

type Handler = dyn Fn(Request) -> Response;
#[derive(Default)]
pub struct Router {
    routes: HashMap<(HttpMethod, String), Box<Handler>>,
}

impl Router {
    fn insert<S>(&mut self, route: &str, method: HttpMethod, handler: S)
    where
        S: Service + 'static,
    {
        let handler: Box<Handler> = Box::new(move |req| match handler.call(req) {
            Ok(resp) => resp,
            Err(e) => e.into_response(),
        });
        self.routes.insert((method, route.to_owned()), handler);
    }

    pub fn get<S: Service + 'static>(&mut self, route: &str, handler: S) {
        self.insert(route, HttpMethod::GET, handler);
    }

    pub fn patch<S: Service + 'static>(&mut self, route: &str, handler: S) {
        self.insert(route, HttpMethod::PATCH, handler);
    }

    pub fn post<S: Service + 'static>(&mut self, route: &str, handler: S) {
        self.insert(route, HttpMethod::POST, handler);
    }

    pub fn put<S: Service + 'static>(&mut self, route: &str, handler: S) {
        self.insert(route, HttpMethod::PUT, handler);
    }

    pub fn delete<S: Service + 'static>(&mut self, route: &str, handler: S) {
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
