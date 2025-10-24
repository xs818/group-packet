use crate::DB;
use crate::cache::CacheManager;
use crate::config::APPCONFIG;
use crate::config::appconfig::LogLevel;
use crate::midle_ware::{OperateLogMid, RequestLogMid};
use crate::router::WebApi;
use axum::middleware;
use axum::response::IntoResponse;
use axum::{Router, http::StatusCode};
use dotenv::dotenv;
use migration::{Migrator, MigratorTrait};
use std::env;
use std::time::Duration;
use tokio::signal;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::predicate::NotForContentType;
use tower_http::compression::{CompressionLayer, DefaultPredicate, Predicate};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tower_http::timeout::TimeoutLayer;
use tracing::info;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{
    EnvFilter, Registry,
    fmt::{self, time},
};
// use crate::chain::{event::start, };

#[derive(Default)]
pub struct App;

impl App {
    pub fn app_version() -> String {
        "v1.0".to_string()
    }
    pub fn app_name() -> &'static str {
        "GROUP-PACKET"
    }

    pub async fn db_init(&self) {
        DB().await;
        let result = Migrator::up(DB().await, None).await;
        if let Err(e) = result {
            tracing::error!("Failed to migrate database: {}", e);
            std::process::exit(1);
        }
        CacheManager::init()
            .await
            .expect("Failed to initialize cache manager");
        // self.worker_init().await
    }

    pub async fn worker_init(self) -> Self {
        // let p = processor_job().await;
        // tokio::spawn(async move {
        // p.run().await;
        // });
        // s_sys_job::update_job().await;
        self
    }

    pub async fn run() {
        dotenv().ok();
        let lconfig = APPCONFIG.logger.clone();
        let file_appender = tracing_appender::rolling::daily(lconfig.log_dir, lconfig.file_name);
        let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

        let (std_non_blocking, _guard) = tracing_appender::non_blocking(std::io::stdout());

        let get_level = match lconfig.level {
            LogLevel::Trace => tracing::Level::TRACE,
            LogLevel::Debug => tracing::Level::DEBUG,
            LogLevel::Info => tracing::Level::INFO,
            LogLevel::Warn => tracing::Level::WARN,
            LogLevel::Error => tracing::Level::ERROR,
            _ => tracing::Level::INFO,
        };

        let format = fmt::format()
            .with_level(true)
            .with_target(true)
            .with_thread_ids(true)
            .with_timer(time::LocalTime::rfc_3339())
            .compact();

        let logger = Registry::default()
            .with(EnvFilter::from_default_env().add_directive(get_level.into()))
            .with(
                fmt::Layer::default()
                    .with_writer(std_non_blocking)
                    .event_format(format.clone())
                    .pretty(),
            )
            .with(
                fmt::Layer::default()
                    .with_writer(non_blocking)
                    .event_format(format),
            );

        tracing::subscriber::set_global_default(logger).expect("Unable to set global subscriber");
        let app = App;
        app.db_init().await;
        if let Err(e) = app.start().await {
            eprintln!("Server startup failed: {}", e);
            std::process::exit(1);
        }
    }

    pub async fn start(self) -> Result<(), Box<dyn std::error::Error>> {
        let serverconfig = APPCONFIG.server.clone();
        let addr = format!("{}:{}", serverconfig.binding, serverconfig.port);

        tracing::info!(
            "Server is running on {}:{}",
            serverconfig.host,
            serverconfig.port
        );
        let app = self.routes();
        let app = self.configure_middlewares(app);
        self.task().await;
        self.start_http_server(app, &addr).await
        // if serverconfig.ssl.enable {
        //     self.start_https_server(app, &addr).await
        // } else {
        //     self.start_http_server(app, &addr).await
        // }
    }

    async fn start_http_server(
        &self,
        app: Router,
        addr: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::AddrInUse {
                format!("Port is occupied: {}", addr)
            } else {
                format!("Failed to bind address: {} - {}", addr, e)
            }
        })?;

        tracing::info!("Starting HTTP server on {}", addr);
        axum::serve(listener, app.into_make_service())
            .with_graceful_shutdown(App::shutdown_signal())
            .await
            .map_err(|e| format!("HTTP server error: {}", e))?;

        Ok(())
    }

    fn routes(&self) -> Router {
        let serverconfig = APPCONFIG.server.clone();
        let staticdir = ServeDir::new(&serverconfig.static_dir);
        Router::new()
            .nest_service("/static", staticdir)
            .nest("/api/v1", self.set_auth_middleware(WebApi::routers()))
            .layer(middleware::from_fn(RequestLogMid))
    }

    pub fn set_auth_middleware(&self, router: Router) -> Router {
        router.layer(middleware::from_fn(OperateLogMid))
        // .layer(middleware::from_fn(ApiMid))
        // .layer(middleware::from_fn(AuthMid))
        //.layer(middleware::from_extractor::<UserInfo>())
    }

    async fn task(&self) {
        // tokio::spawn(start());
    }

    fn configure_middlewares(&self, mut app: Router) -> Router {
        let serverconfig = APPCONFIG.server.clone();

        // CORS Settings
        app = app.layer(self.configure_cors(&serverconfig));

        // Payload limit
        if let Some(limit) = serverconfig.middlewares.limit_payload.clone() {
            if limit.enable {
                if let Ok(size) = byte_unit::Byte::parse_str(&limit.body_limit, true) {
                    app = app.layer(axum::extract::DefaultBodyLimit::max(size.as_u64() as usize));
                    tracing::info!(
                        data = &limit.body_limit,
                        "[Middleware] Adding limit payload"
                    );
                }
            }
        }

        // Panic handling
        if let Some(catch_panic) = serverconfig.middlewares.catch_panic {
            if catch_panic.enable {
                app = app.layer(CatchPanicLayer::custom(Self::handle_panic));
            }
        }

        // Compression
        if let Some(compression) = serverconfig.middlewares.compression.clone() {
            if compression.enable {
                let predicate =
                    DefaultPredicate::new().and(NotForContentType::new("text/event-stream"));
                app = app.layer(CompressionLayer::new().compress_when(predicate));
                tracing::info!("[Middleware] Adding compression layer");
            }
        }

        // Timeout
        if let Some(timeout_request) = serverconfig.middlewares.timeout_request {
            if timeout_request.enable {
                app = app.layer(TimeoutLayer::new(Duration::from_millis(
                    timeout_request.timeout,
                )));
                tracing::info!("[Middleware] Adding timeout layer");
            }
        }

        app
    }

    fn configure_cors(&self, serverconfig: &crate::config::appconfig::Server) -> CorsLayer {
        let mut cors = CorsLayer::new();

        if let Some(corsconfig) = serverconfig.middlewares.cors.clone() {
            if corsconfig.enable {
                if let Some(allow_origins) = corsconfig.allow_origins {
                    let origins: Result<Vec<_>, _> = allow_origins
                        .into_iter()
                        .map(|origin| origin.parse())
                        .collect();
                    if let Ok(origins) = origins {
                        cors = cors.allow_origin(origins);
                    }
                }

                if let Some(allow_headers) = corsconfig.allow_headers {
                    let headers: Result<Vec<_>, _> = allow_headers
                        .into_iter()
                        .map(|header| header.parse())
                        .collect();
                    if let Ok(headers) = headers {
                        cors = cors.allow_headers(headers);
                    }
                }

                if let Some(allow_methods) = corsconfig.allow_methods {
                    let methods: Result<Vec<_>, _> = allow_methods
                        .into_iter()
                        .map(|method| method.parse())
                        .collect();
                    if let Ok(methods) = methods {
                        cors = cors.allow_methods(methods);
                    }
                }

                if let Some(max_age) = corsconfig.max_age {
                    cors = cors.max_age(Duration::from_secs(max_age));
                }
            }
        }

        cors.allow_credentials(true)
    }

    async fn shutdown_signal() {
        let ctrl_c = async {
            signal::ctrl_c()
                .await
                .expect("failed to install Ctrl+C handler");
        };

        #[cfg(unix)]
        let terminate = async {
            signal::unix::signal(signal::unix::SignalKind::terminate())
                .expect("failed to install signal handler")
                .recv()
                .await;
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        }

        info!("signal received, starting graceful shutdown");
    }

    #[allow(clippy::needless_pass_by_value)]
    fn handle_panic(err: Box<dyn std::any::Any + Send + 'static>) -> axum::response::Response {
        let err = err.downcast_ref::<String>().map_or_else(
            || err.downcast_ref::<&str>().map_or("no error details", |s| s),
            |s| s.as_str(),
        );

        tracing::error!(err.msg = err, "server_panic");

        (StatusCode::INTERNAL_SERVER_ERROR, "message".to_string()).into_response()
    }
}
