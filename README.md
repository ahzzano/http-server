# Http Server
Basic HTTP Server implementation in Rust using tokio that can function as a minimal backend server. Used Tokio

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