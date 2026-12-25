use super::*;

#[test]
fn test_default_config() {
    let config = AppConfig::default();
    assert_eq!(config.port, 3000);
    assert_eq!(config.host, "0.0.0.0");
    assert!(config.database_url.contains("postgres://"));
}

#[test]
fn test_config_from_settings() {
    let mut settings = config::Config::builder();
    settings = settings.set_override("host", "127.0.0.1").unwrap();
    settings = settings.set_override("port", 8080).unwrap();

    let config = AppConfig::from_settings(settings.build().unwrap()).unwrap();
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 8080);
}

#[test]
fn validate_accepte_le_secret_dev_hors_production() {
    let config = AppConfig::default();
    assert!(config.validate().is_ok());
}

#[test]
fn validate_rejete_un_secret_faible_en_production() {
    let prod = |jwt_secret: &str| AppConfig {
        environment: "production".to_string(),
        jwt_secret: jwt_secret.to_string(),
        ..Default::default()
    };
    assert!(prod("dev-only-insecure-secret").validate().is_err());
    assert!(prod("trop-court").validate().is_err());
    assert!(prod(&"x".repeat(64)).validate().is_ok());
}
