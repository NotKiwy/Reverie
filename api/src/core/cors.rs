use tower_http::cors::{Any, CorsLayer};

pub fn __cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
}
