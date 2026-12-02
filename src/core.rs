use crate::{
    http::{Request, Response},
    router::IntoResponse,
};

type ApiResult = Result<Response, Box<dyn IntoResponse + 'static>>;

// Handler is simply middleware
pub type Handler<E: IntoResponse + 'static> = fn(Request) -> Result<Response, E>;
pub type Middleware<E: IntoResponse + 'static> = fn(Handler<E>) -> Handler<E>;

// For shared Handlers/Middleware, Use Arc<Middleware>
// For dynamic Handlers/Middleware, use Box<Handler>
