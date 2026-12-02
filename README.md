# Http Server
Basic HTTP Server implementation in Rust using tokio that can function as a minimal backend server

# Scope
## MVP
### General
- [ ] Implement basic CRUD operations 
- [x] Implement request and response parsing
- [x] Implement basic HTTP Methods
- [x] Implement basic HTTP routing
### Middleware 
- [x] Global middleware for a router
- [x] Rate Limiter
- [ ] IP Blocker
### Services / Routes 
- [ ] Service per route
## Nice to Have
### General
- [ ] Return basic HTML files
- [x] Async server
### Services / Routes 
- [ ] Nested routes 
- [ ] Dynamic routes
### Middleware 
- [x] Per Route Middleware