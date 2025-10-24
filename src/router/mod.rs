use axum::Router;
pub mod group;
pub mod user;
pub struct WebApi;
use crate::midle_ware::jwt::UserInfo;
use axum::middleware;
impl WebApi {
    pub fn routers() -> Router {
        let mut router = Router::new();
        router = user::add_routers(router);

        let group_router =
            group::add_routers(Router::new()).layer(middleware::from_extractor::<UserInfo>());
        router = router.merge(group_router);

        router
    }
}
