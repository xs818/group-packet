use super::{auth::ReqCtx, jwt::UserInfo};
use crate::cache::CacheManager;
use crate::common::result::RespDataString;

use axum::{extract::Request, http::StatusCode, middleware::Next, response::IntoResponse};
use chrono::Local;
use std::time::{Duration, Instant};

pub async fn operate_log_fn_mid(
    req: Request,
    next: Next,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let req_ctx = match req.extensions().get::<ReqCtx>() {
        Some(x) => x.clone(),
        None => return Ok(next.run(req).await),
    };

    // let ctx_user = match req.extensions().get::<UserInfo>() {
    //     Some(x) => x.clone(),
    //     None => return Ok(next.run(req).await),
    // };

    let now = Instant::now();
    let res_end = next.run(req).await;
    let duration = now.elapsed();
    let respdata = match res_end.extensions().get::<RespDataString>() {
        Some(x) => x.0.clone(),
        None => "".to_string(),
    };

    oper_log_add(
        req_ctx,
        UserInfo::default(),
        respdata,
        "1".to_string(),
        "".to_string(),
        duration,
    )
    .await;
    Ok(res_end)
}

pub async fn oper_log_add(
    ctx: ReqCtx,
    ctx_user: UserInfo,
    respdata: String,
    status: String,
    err_msg: String,
    duration: Duration,
) {
    tokio::spawn(async move {
        match oper_log_add_fn(ctx, ctx_user, respdata, status, err_msg, duration).await {
            Ok(_) => {}
            Err(e) => {
                tracing::info!("Failed to add log: {}", e.to_string());
            }
        };
    });
}

pub async fn oper_log_add_fn(
    ctx: ReqCtx,
    ctx_user: UserInfo,
    res: String,
    status: String,
    err_msg: String,
    duration: Duration,
) -> Result<impl IntoResponse, String> {
    let path = &ctx.path;
    let cache = CacheManager::instance().await;

    let now = Local::now().naive_local();
    // Print log
    let req_data = ctx.clone();
    let res_data = res.clone();
    let err_msg_data = err_msg.clone();
    let duration_data = duration;

    file_log(req_data, now, duration_data, res_data, err_msg_data);

    Ok(())
}
fn file_log(
    req_data: ReqCtx,
    now: chrono::NaiveDateTime,
    duration_data: Duration,
    res_data: String,
    err_msg_data: String,
) {
    tracing::info!(
        "\nRequest path:{:?}\nCompletion time:{:?}\nDuration:{:?} microseconds | {:?} milliseconds\nRequest data:{:?}\nResponse data:{}\nError info:{:?}\n",
        req_data.path.clone(),
        now,
        duration_data.as_micros(),
        duration_data.as_millis(),
        req_data,
        res_data,
        err_msg_data,
    );
}
