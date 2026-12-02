use crate::{core::Service, service::Layer};

enum RateLimiterError {
    TooManyRequests,
}

pub struct RateLimiter {}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {}
    }
}

impl<S: Service> Layer<S> for RateLimiter {
    type Service = RateLimiterService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimiterService { inner }
    }
}

pub struct RateLimiterService<S: Service> {
    inner: S,
}

impl<S: Service> Service for RateLimiterService<S> {
    type Error = S::Error;

    fn call(&self, req: crate::http::Request) -> Result<crate::http::Response, Self::Error> {
        self.inner.call(req)
    }
}
