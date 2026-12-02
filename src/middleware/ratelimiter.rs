use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

use crate::{
    core::Service,
    http::{self, ContentType, HttpStatus, Response, TextType},
    router::IntoResponse,
    service::Layer,
};

pub enum RateLimiterError<E> {
    Blocked,
    PoisonedMutex,
    Inner(E),
}

impl<E> IntoResponse for RateLimiterError<E> {
    fn into_response(self) -> http::Response {
        Response::builder()
            .content_type(ContentType::Text(TextType::Plain))
            .status_code(HttpStatus::Forbidden)
            .to_response()
    }
}

struct Bucket {
    level: f64,
    last: Instant,
}
struct Shared {
    bucket: Mutex<Bucket>,
    capacity: f64,
    rate: f64, // T per second
}

impl Shared {
    fn try_acquire<E>(&self) -> Result<(), RateLimiterError<E>> {
        let mut b = self
            .bucket
            .lock()
            .map_err(|_| RateLimiterError::PoisonedMutex)?;
        let now = Instant::now();

        let leaked = now.duration_since(b.last).as_secs_f64() * self.rate;
        b.level = (b.level - leaked).max(0.0);
        b.last = now;

        if b.level + 1.0 > self.capacity {
            Err(RateLimiterError::Blocked)
        } else {
            b.level += 1.0;
            Ok(())
        }
    }

    pub fn new(size: f64, rate: f64) -> Self {
        Self {
            capacity: size,
            rate,
            bucket: Mutex::new(Bucket {
                level: 0.0,
                last: Instant::now(),
            }),
        }
    }
}

pub struct RateLimiter {
    bucket: Arc<Shared>,
}

impl RateLimiter {
    pub fn new(size: f64, rate: f64) -> Self {
        Self {
            bucket: Arc::new(Shared::new(size, rate)),
        }
    }
}

impl<S: Service> Layer<S> for RateLimiter {
    type Service = RateLimiterService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimiterService {
            inner,
            bucket: Arc::clone(&self.bucket),
        }
    }
}

pub struct RateLimiterService<S: Service> {
    inner: S,
    bucket: Arc<Shared>,
}

impl<S: Service> Service for RateLimiterService<S>
where
    <S as Service>::Error: Send,
{
    type Error = RateLimiterError<S::Error>;

    async fn call(&self, req: http::Request) -> Result<http::Response, Self::Error> {
        self.bucket.try_acquire()?;
        self.inner.call(req).await.map_err(RateLimiterError::Inner)
    }
}
