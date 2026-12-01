use std::collections::HashMap;

use crate::http::{HttpMethod, HttpStatus, Request, Response};

type HttpHandler<'a> = fn(Request) -> Response<'a>;

#[derive(Default)]
pub struct Router<'a> {
    routes: HashMap<&'a str, (HttpMethod, HttpHandler<'a>)>,
}

impl<'a> Router<'a> {
    pub fn new() -> Self {
        Router {
            routes: HashMap::new(),
        }
    }

    pub fn get(&mut self, route: &'a str, handler: HttpHandler<'a>) {
        self.routes.insert(route, (HttpMethod::GET, handler));
    }
    pub fn post(&mut self, route: &'a str, handler: HttpHandler<'a>) {
        self.routes.insert(route, (HttpMethod::POST, handler));
    }

    pub fn patch(&mut self, route: &'a str, handler: HttpHandler<'a>) {
        self.routes.insert(route, (HttpMethod::PATCH, handler));
    }

    pub fn put(&mut self, route: &'a str, handler: HttpHandler<'a>) {
        self.routes.insert(route, (HttpMethod::PUT, handler));
    }

    pub fn delete(&mut self, route: &'a str, handler: HttpHandler<'a>) {
        self.routes.insert(route, (HttpMethod::DELETE, handler));
    }

    pub fn route(&self, request: Request) -> Response<'a> {
        let path = request.path();

        let route = self.routes.get(path);

        let response = match route {
            Some((method, handler)) if method == request.method() => handler(request),
            Some(_) => Response::builder()
                .status_code(HttpStatus::NotImplemented)
                .to_response(),
            None => Response::builder()
                .status_code(HttpStatus::NotFound)
                .to_response(),
        };

        response
    }
}
