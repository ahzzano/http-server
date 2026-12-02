pub trait Apply<S> {
    type Out;
    fn apply(&self, s: S) -> Self::Out;
}

pub trait Layer<S> {
    type Service;
    fn layer(&self, inner: S) -> Self::Service;
}
// Cons List for stacking middleware
pub struct Nil;
pub struct Cons<Head, Tail>(Head, Tail);

impl<S> Apply<S> for Nil {
    type Out = S;

    fn apply(&self, s: S) -> S {
        s
    }
}

impl<S, H, T> Apply<S> for Cons<H, T>
where
    T: Apply<S>,
    H: Layer<T::Out>,
{
    type Out = H::Service;

    fn apply(&self, s: S) -> Self::Out {
        self.0.layer(self.1.apply(s))
    }
}

pub struct ServiceBuilder<L> {
    service: L,
}

impl Default for ServiceBuilder<Nil> {
    fn default() -> Self {
        Self::new()
    }
}

impl ServiceBuilder<Nil> {
    pub fn new() -> Self {
        Self { service: Nil }
    }
}

impl<L> ServiceBuilder<L> {
    pub fn layer<N>(self, new: N) -> ServiceBuilder<Cons<N, L>> {
        ServiceBuilder {
            service: Cons(new, self.service),
        }
    }

    pub fn service<S>(self, svc: S) -> L::Out
    where
        L: Apply<S>,
    {
        self.service.apply(svc)
    }
}
