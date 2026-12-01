use std::{collections::HashMap, convert::Infallible};

use crate::http::{HttpMethod, HttpStatus, Request, Response};

pub trait IntoResponse {
    fn into_response(self) -> Response<'static>;
}

impl IntoResponse for Infallible {
    fn into_response(self) -> Response<'static> {
        match self {}
    }
}

type Handler<'a, E> = fn(Request) -> Result<Response<'a>, E>;
type BoxedHandler<'a> = Box<dyn Fn(Request) -> Response<'a>>;

#[derive(Default)]
pub struct Router<'a> {
    routes: HashMap<&'a str, (HttpMethod, BoxedHandler<'a>)>,
}

impl<'a> Router<'a> {
    pub fn new() -> Self {
        Router {
            routes: HashMap::new(),
        }
    }

    fn insert<E: IntoResponse + 'static>(
        &mut self,
        route: &'a str,
        method: HttpMethod,
        handler: Handler<'static, E>,
    ) {
        self.routes.insert(
            route,
            (
                method,
                Box::new(move |req| match handler(req) {
                    Ok(res) => res,
                    Err(e) => e.into_response(),
                }),
            ),
        );
    }

    pub fn get<E: IntoResponse + 'static>(&mut self, route: &'a str, handler: Handler<'static, E>) {
        self.insert(route, HttpMethod::GET, handler);
    }

    pub fn patch<E: IntoResponse + 'static>(
        &mut self,
        route: &'a str,
        handler: Handler<'static, E>,
    ) {
        self.insert(route, HttpMethod::PATCH, handler);
    }

    pub fn post<E: IntoResponse + 'static>(
        &mut self,
        route: &'a str,
        handler: Handler<'static, E>,
    ) {
        self.insert(route, HttpMethod::POST, handler);
    }

    pub fn put<E: IntoResponse + 'static>(&mut self, route: &'a str, handler: Handler<'static, E>) {
        self.insert(route, HttpMethod::PUT, handler);
    }

    pub fn delete<E: IntoResponse + 'static>(
        &mut self,
        route: &'a str,
        handler: Handler<'static, E>,
    ) {
        self.insert(route, HttpMethod::DELETE, handler);
    }

    pub fn route(&self, request: Request) -> Response<'a> {
        let path = request.path();

        let route = self.routes.get(path);

        match route {
            Some((method, handler)) if method == request.method() => handler(request),
            Some(_) => Response::builder()
                .status_code(HttpStatus::NotImplemented)
                .to_response(),
            None => Response::builder()
                .status_code(HttpStatus::NotFound)
                .to_response(),
        }
    }
}
