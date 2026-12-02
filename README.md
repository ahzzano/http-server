# Http Server
Basic HTTP Server implementation in Rust using tokio that can function as a minimal backend server. Used Tokio

# Architecture
This section covers the architecture of the program 

## The HTTP Server 
The `Server` struct handles all the general runtime of the server. 
`Server` only has two methods exposed. `Server::run()` and `Server::new()`

`Server::new()` takes in a `ServerConfig` struct which contains the config of the Server, and a Router;
Once this is running, call `Server::run()` in the main function to start the server.

## Routes, Services, and Middleware
### Service
We can think of each route as a `Service`. When creating a new `Service`, you have to store it in a user-defined struct 
that implements the `Service` trait as shown in the example below

```rs
pub struct IndexService;

impl Service for IndexService {
    type Error = Infallible;

    async fn call(
        &self,
        _req: http_server::http::Request,
    ) -> Result<http_server::http::Response, Self::Error> {
        Ok(Response::builder()
            .body("Hello world".to_owned())
            .to_response())
    }
}
```

Call is the one handling the route handling itself

### Middleware 
We can think of middleware as simply a function that takes in a `Service` and a *transformation* function that morphs the `Service` then outputs another `Service`. 
Even better, middlewares themselves are services that simply pass along the request.

We could think of Middleware as plainly

```
fn middleware(request, next) -> Result<request, ...> {
    // Insert Middleware Logic Here
    next(request)
}

fn handler(request) -> Result<request, ...> {
    // actual request is handled here
}
```

We can even stack this further as shown in the following example.

mw1(req)
|
*--mw2(req)
    |  
    *--mw3(req)
        |
        *---->handler(req) -> response

With this in mind, we model this approach using Rust's type system. Because we are using the type system 
to enforce this relationship, I used a Linked list for this instead. Specifically, a variant of a linked list 
called a Cons list. This linked list is more often seen in functional programming languages like Haskell where 
you represent the nodes as a union of either `Null` or `Node(Item, Next)`.

In `core.rs`, you can see `Service` and `Middleware` traits that simply have `fn call()` that output some future.

In `service.rs`, this is where the logic of building services lives. There are two 
traits here. These are `Apply<S>` and `Layer<S>` where `S` is a `Service`. 
`Layer` is the in-between stages of the service (the middleware) and the `Apply` is used for the actual handler.
This was structured so that `Layer` will always ask for an output type and Apply will simply transform that into a usable Service 
for the router.

### Router 
Router expects a handler of the form `fn(Request) -> Response<Response, E: IntoResponse>`. 
Because this was implemented using `tokio`, specific adjustments have to be made in order to 
make this handler type async friendly. 

Router stores a `HashMap<(HttpMethod, String), Box<Handler>>`. This was done because typically,
we want the http server to map the same path but can take in multiple methods. 

# Hello World
1. Define a `ServerConfig`
    ```rs
    let server_config = ServerConfig {
        host: String::from("127.0.0.1:6370"),
        max_connections: 1000,
        max_timeout: Duration::from_secs(2),
    };
    ```
2. Create a router using `router::default()`. No need to worry about other values for now 
3. Create a struct that implements a service. 
    ```rs
    struct IndexService;
    ```

    We can also store other properties inside the struct if need.
    ```rs 
    struct ImageService {
        bucket: URL
    }
    ```
3. Implement the Service trait 
    ```rs 
    impl Service for IndexService {
    type Error = Infallible;

    async fn call(
        &self,
        _req: http_server::http::Request,
    ) -> Result<http_server::http::Response, Self::Error> {
        Ok(Response::builder()
            .body("Hello world".to_owned())
            .to_response())
        }
    }
    ```

    For services that should never fail, use the Infallible type as it's Error type 
4. Add the service to the router like so 
    ```rs 
    router.get("/", IndexService);
    ```
6. Create the http server using `Server::new()`
    ```rs
    let server = Server::new(server_config, router);
    ```
7. Run `server.run()` and now it works

# Benchmarks 
## Methodology 
This was tested using `oha`
## Results
Success rate: 99.93%
Total:        10.0058 sec
Slowest:      9.9986 sec
Fastest:      0.0000 sec
Average:      0.0019 sec
Requests/sec: 111361.1349

Total data:   11.68 MiB
Size/request: 11 B
Size/sec:     1.17 MiB

# Scope
## MVP
### General
- [x] Implement basic CRUD operations 

    You can already build a basic CRUD App with this on the backend side. Just install a SQL library and you're good to go :D
- [x] Implement request and response parsing
- [x] Implement basic HTTP Methods
- [x] Implement basic HTTP routing
### Middleware 
- [x] Global middleware for a router
- [x] Rate Limiter (Metered)
### Services / Routes 
- [x] Service per route

### Concurrency 
- [x] Task per connection
- [x] Add keep-alive loop

## Nice to Have
### General
- [ ] Return basic HTML files
- [x] Async server
### Services / Routes 
- [ ] Nested routes 
- [ ] Dynamic routes
### Middleware 
- [x] Per Route Middleware
- [ ] Logger
- [ ] IP Blocker