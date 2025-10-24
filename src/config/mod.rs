pub mod appconfig;
use appconfig::AppConfig;
use once_cell::sync::Lazy;
pub static APPCONFIG: Lazy<AppConfig> = Lazy::new(self::AppConfig::init);
