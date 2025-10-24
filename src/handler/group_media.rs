use crate::dto::group_request::*;
use crate::dto::group_response::*;
use crate::handler::prelude::*;
use crate::midle_ware::jwt::UserInfo;
use axum::extract::{Multipart, Path as AxumPath, Query};
use chrono::Utc;
use serde::Deserialize;
use std::path::Path;
use tokio::fs;
use uuid::Uuid;

/// Image upload query parameters
#[derive(Debug, Deserialize)]
pub struct ImageUploadQuery {
    pub session_id: Option<String>,
    pub image_type: Option<String>,
}

/// Image upload handler
pub async fn upload_image(
    Query(query): Query<ImageUploadQuery>,
    user_info: UserInfo,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let user_id = user_info.id as i32;
    let image_type = query.image_type.unwrap_or_else(|| "product".to_string());

    // Create upload directory
    let upload_dir = format!("{}/images/{}", APPCONFIG.server.static_dir, user_id);
    if let Err(e) = fs::create_dir_all(&upload_dir).await {
        error!("Failed to create upload directory: {}", e);
        return ApiResponse::custom(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create upload directory".to_string(),
        );
    }

    let image_id = Uuid::new_v4().to_string();
    let mut image_name = String::new();
    let mut image_size = 0u64;
    let mut file_extension = String::new();

    // Process multipart data
    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        if field.name() == Some("image") {
            if let Some(filename) = field.file_name() {
                image_name = filename.to_string();
                file_extension = Path::new(filename)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .unwrap_or("jpg")
                    .to_string();
            }

            if let Ok(data) = field.bytes().await {
                image_size = data.len() as u64;

                // Validate file size (max 10MB)
                if image_size > 10 * 1024 * 1024 {
                    return ApiResponse::custom(
                        StatusCode::BAD_REQUEST,
                        "Image file size cannot exceed 10MB".to_string(),
                    );
                }

                // Validate file type
                if !is_valid_image_type(&data) {
                    return ApiResponse::custom(
                        StatusCode::BAD_REQUEST,
                        "Unsupported file type, please upload jpg, png, gif or webp format images"
                            .to_string(),
                    );
                }

                // Generate filename
                let filename = format!("{}.{}", image_id, file_extension);
                let file_path = Path::new(&upload_dir).join(&filename);

                // Save file
                if let Err(e) = fs::write(&file_path, &data).await {
                    error!("Failed to save image file: {}", e);
                    return ApiResponse::custom(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Failed to save image file".to_string(),
                    );
                }

                // Generate access URL (relative to static file service path)
                let image_url = format!("/static/images/{}/{}", user_id, filename);

                // Store image info to Redis
                let cache = CacheManager::instance().await;
                let image_key = format!("image:{}", image_id);

                let image_info = ImageInfo {
                    image_id: image_id.clone(),
                    image_url: image_url.clone(),
                    image_name: image_name.clone(),
                    image_size,
                    image_type: image_type.clone(),
                    created_at: Utc::now().to_rfc3339(),
                };

                let image_data =
                    serde_json::to_string(&image_info).unwrap_or_else(|_| "{}".to_string());

                // Store for 7 days
                let _ = cache.set_string_ex(&image_key, &image_data, 604800).await;

                // If there is an associated session, also store in session
                if let Some(session_id) = query.session_id.as_ref() {
                    let product_key = format!("group_product:{}", session_id);

                    // Update image info in product info
                    if let Ok(mut product_info) =
                        cache.get_value::<ProductInfoResponse>(&product_key).await
                    {
                        product_info.image_id = Some(image_id.clone());
                        product_info.image_url = Some(image_url.clone());
                        product_info.image_info = Some(ImageInfoResponse {
                            image_id: image_id.clone(),
                            image_url: image_url.clone(),
                            image_name: image_name.clone(),
                            image_size,
                            image_type: image_type.clone(),
                            created_at: Utc::now(),
                        });

                        let product_data = serde_json::to_string(&product_info)
                            .unwrap_or_else(|_| "{}".to_string());

                        let _ = cache
                            .set_string_ex(&product_key, &product_data, 86400)
                            .await;
                    }
                }

                let response = ImageUploadResponse {
                    image_id,
                    image_url,
                    image_name,
                    image_size,
                    image_type,
                    uploaded_at: Utc::now().to_rfc3339(),
                };

                return ApiResponse::ok(response);
            }
        }
    }

    ApiResponse::custom(StatusCode::BAD_REQUEST, "No image file found".to_string())
}

/// Validate image file type
fn is_valid_image_type(data: &[u8]) -> bool {
    if data.len() < 4 {
        return false;
    }

    // Check file header
    match &data[0..4] {
        [0xFF, 0xD8, 0xFF, _] => true,    // JPEG
        [0x89, 0x50, 0x4E, 0x47] => true, // PNG
        [0x47, 0x49, 0x46, 0x38] => true, // GIF
        [0x52, 0x49, 0x46, 0x46] => {
            // Might be WebP, need further check
            data.len() >= 12 && &data[8..12] == b"WEBP"
        }
        _ => false,
    }
}

/// Get image info
pub async fn get_image_info(AxumPath(image_id): AxumPath<String>) -> impl IntoResponse {
    let cache = CacheManager::instance().await;
    let image_key = format!("image:{}", image_id);

    let image_info: ImageInfo = match cache.get_value(&image_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(StatusCode::NOT_FOUND, "Image does not exist".to_string());
        }
    };

    ApiResponse::ok(image_info)
}

/// Delete image
pub async fn delete_image(
    AxumPath(image_id): AxumPath<String>,
    user_info: UserInfo,
) -> impl IntoResponse {
    let user_id = user_info.id as i32;
    let cache = CacheManager::instance().await;
    let image_key = format!("image:{}", image_id);

    // Get image info
    let image_info: ImageInfo = match cache.get_value(&image_key).await {
        Ok(data) => data,
        Err(_) => {
            return ApiResponse::custom(StatusCode::NOT_FOUND, "Image does not exist".to_string());
        }
    };

    // Verify image ownership
    if !image_info.image_url.contains(&user_id.to_string()) {
        return ApiResponse::custom(
            StatusCode::FORBIDDEN,
            "No permission to delete this image".to_string(),
        );
    }

    // Delete file
    if let Err(e) = fs::remove_file(&image_info.image_url).await {
        error!("Failed to delete image file: {}", e);
        // Continue execution, clear cache even if file deletion fails
    }

    // Delete cache
    let _ = cache.remove(&image_key).await;

    ApiResponse::ok(serde_json::json!({
        "message": "Image deleted successfully",
        "image_id": image_id
    }))
}
