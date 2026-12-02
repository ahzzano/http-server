use crate::{
    http::{Request, Response},
    router::IntoResponse,
};

pub trait Service {
    type Error: IntoResponse;
    fn call(&self, req: Request) -> Result<Response, Self::Error>;
}

// Goals
// MVP:
// - [ ] Global middleware
//
// Nice to have
// - [ ] Per-route middleware
pub trait Middleware<S: Service> {
    type Error: IntoResponse;
    fn call(&self, req: Request) -> Result<Response, Self::Error>;
}
