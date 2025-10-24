use crate::handler::group::*;
use crate::handler::group_media::*;
use crate::handler::sse::{get_sse_connections, stream_group_status};
use axum::Router;
use axum::routing::{delete, get, post};

pub fn add_routers(router: Router) -> Router {
    router
        // Group session management
        .route("/group/init", post(init_group_session))
        .route("/group/:session_id", get(get_session_status))
        // Group creation process
        .route("/group/product", post(save_product_info))
        .route("/group/rules", post(save_group_rules))
        .route("/group/create", post(create_group_activity))
        // Group progress and details
        .route("/group/progress/:activity_id", get(get_group_progress))
        // Group participation
        .route("/group/join", post(join_group))
        // Image upload and management
        .route("/group/upload-image", post(upload_image))
        .route("/group/image/:image_id", get(get_image_info))
        .route("/group/image/:image_id", delete(delete_image))
        // SSE real-time updates
        .route("/group/stream/:activity_id", get(stream_group_status))
        .route("/group/connections/:activity_id", get(get_sse_connections))
}
