use crate::handler::user::*;
use axum::Router;
use axum::routing::{get, post};

pub fn add_routers(router: Router) -> Router {
    router
        .route("/auth/nonce", post(get_nonce))
        .route("/auth/verify-login", post(verify_login))
}
