use axum::{
    body::Body, extract::OriginalUri, extract::Request, http::StatusCode, middleware::Next,
    response::IntoResponse,
};
use http_body_util::BodyExt;
use tracing::info;

#[derive(Clone, Debug, Default)]
pub struct ReqCtx {
    pub ori_uri: String,
    pub path: String,
    pub path_params: String,
    pub method: String,
}

/// Intelligently determine whether to read request body
///
/// Logic:
/// 1. File upload interface (multipart/form-data) - do not read
/// 2. JSON API with small content (<1MB) - read
/// 3. JSON API with large content (≥1MB) - do not read
/// 4. Other cases - judge by size
fn should_read_request_body(content_type: &str, path: &str, content_length: usize) -> bool {
    // 1. File upload interface: multipart/form-data do not read body
    if content_type.contains("multipart/form-data") {
        return false;
    }

    // 2. File upload related paths do not read body (even if not multipart)
    if path.contains("/upload") || path.contains("/image") {
        return false;
    }

    // 3. JSON API with small content: read body for logging
    if content_type.contains("application/json") {
        return true;
    }

    // // 4. Other small content: read
    // if content_length > 0 && content_length <= 1024 * 1024 {
    //     return true;
    // }

    // 5. Large content or empty content: do not read
    false
}

pub async fn request_log_fn_mid(
    req: Request,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let (parts, body) = req.into_parts();

    let method = parts.method.to_string();
    let uri = parts.uri.clone();
    let path = uri.path().to_string();
    let query = uri.query().unwrap_or("").to_string();

    let user_agent = parts
        .headers
        .get(axum::http::header::USER_AGENT)
        .map_or("", |h| h.to_str().unwrap_or(""))
        .to_string();

    let content_type = parts
        .headers
        .get(axum::http::header::CONTENT_TYPE)
        .map_or("", |h| h.to_str().unwrap_or(""))
        .to_string();

    // Get Content-Length header to estimate body size
    let content_length = parts
        .headers
        .get(axum::http::header::CONTENT_LENGTH)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    // Intelligently determine whether to read body
    let should_read_body = should_read_request_body(&content_type, &path, content_length);

    let (body_display, rebuilt_request) = if should_read_body {
        // Cases that need to read body: JSON API or small files
        let body_bytes = axum::body::to_bytes(body, content_length)
            .await
            .map_err(|e| {
                (
                    StatusCode::BAD_REQUEST,
                    format!("Failed to read request body: {}", e),
                )
            })?;

        let body_content = String::from_utf8_lossy(&body_bytes);
        let display = if body_content.len() > 500 {
            format!("{}...(truncated)", &body_content[..500])
        } else {
            body_content.to_string()
        };

        let request = Request::from_parts(parts, Body::from(body_bytes));
        (display, request)
    } else {
        // Do not need to read body: file upload or large files
        let display = if content_length > 0 {
            format!(
                "<{}: {} bytes>",
                if content_type.contains("multipart") {
                    "file upload"
                } else {
                    "large body"
                },
                content_length
            )
        } else {
            String::new()
        };

        let request = Request::from_parts(parts, body);
        (display, request)
    };

    tracing::info!(
        "http-request method:{} url:{} path:{} query:{} user_agent:{} content_type:{} body_size:{} body:{}",
        method,
        uri,
        path,
        query,
        user_agent,
        content_type,
        content_length,
        body_display
    );

    Ok(next.run(rebuilt_request).await)
}

pub async fn auth_fn_mid(
    req: Request,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let ori_uri_path = if let Some(path) = req.extensions().get::<OriginalUri>() {
        path.0.path().to_owned()
    } else {
        req.uri().path().to_owned()
    };
    let path = ori_uri_path.replacen("/api", "", 1);
    let method = req.method().to_string();
    let path_params = req.uri().query().unwrap_or("").to_string();

    let req_ctx: ReqCtx = ReqCtx {
        ori_uri: if path_params.is_empty() {
            ori_uri_path
        } else {
            format!("{}?{}", ori_uri_path, path_params)
        },
        path,
        path_params,
        method: method.to_string(),
    };

    // Do not need to read body, just add request context
    let mut req = req;
    req.extensions_mut().insert(req_ctx);
    Ok(next.run(req).await)
}
