use crate::{
    http::{Request, Response},
    router::IntoResponse,
};

pub trait Service: Send + Sync {
    type Error: IntoResponse;
    fn call(&self, req: Request) -> impl Future<Output = Result<Response, Self::Error>> + Send;
}

pub trait Middleware<S: Service>: Send + Sync {
    type Error: IntoResponse;
    fn call(&self, req: Request) -> impl Future<Output = Result<Response, Self::Error>> + Send;
}
