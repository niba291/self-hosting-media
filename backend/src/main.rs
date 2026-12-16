mod app;
mod config;
mod core;
mod modules;
mod state;

use std::process::ExitCode;
use std::sync::Arc;

use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();

    let config = match Config::from_env() {
        Ok(config) => Arc::new(config),
        Err(err) => {
            eprintln!("configuration error: {err:#}");
            return ExitCode::FAILURE;
        }
    };
    log_config(&config);

    let pool = match core::db::connect(&config.database_url).await {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!("database error: {err:#}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = core::db::migrate(&pool).await {
        eprintln!("database error: {err:#}");
        return ExitCode::FAILURE;
    }
    tracing::info!("database ready");

    let state = AppState::new(Arc::clone(&config), pool);

    if config.import_on_startup {
        let library_path = config.library_json_path.clone();
        let should_import =
            config.scan_root.is_some() || tokio::fs::metadata(&library_path).await.is_ok();
        if should_import {
            let state = state.clone();
            tokio::spawn(async move {
                tracing::info!("library import started");
                match modules::import::run_import(&state).await {
                    Ok(result) => tracing::info!(
                        run_id = result.run_id,
                        found = result.found,
                        created = result.created,
                        updated = result.updated,
                        removed = result.removed,
                        warnings = result.warnings,
                        "library imported at startup"
                    ),
                    Err(err) => tracing::warn!(
                        path = %library_path.display(),
                        error = %err,
                        "library import failed at startup; continuing in degraded mode"
                    ),
                }
            });
        } else {
            tracing::warn!(
                path = %library_path.display(),
                "library JSON not found; starting with empty library"
            );
        }
    }

    modules::autoimport::spawn(state.clone()).await;

    let app = app::create_app(state);

    let listener = match tokio::net::TcpListener::bind(config.bind_addr).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("failed to bind BIND_ADDR {}: {err}", config.bind_addr);
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(addr = %config.bind_addr, "backend listening");

    if let Err(err) = axum::serve(listener, app).await {
        tracing::error!(error = %err, "server error");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn log_config(config: &Config) {
    tracing::info!(
        bind_addr = %config.bind_addr,
        database_url = %config.database_url,
        thumb_cache_dir = %config.thumb_cache_dir.display(),
        library_json_path = %config.library_json_path.display(),
        scan_root = ?config.scan_root,
        import_on_startup = config.import_on_startup,
        watch_library = config.watch_library,
        clear_thumb_cache_on_import = config.clear_thumb_cache_on_import,
        thumb_width = config.thumb_width,
        thumb_cache_limit_bytes = config.thumb_cache_limit_bytes,
        thumb_concurrency = config.thumb_concurrency,
        thumb_timeout_secs = config.thumb_timeout.as_secs(),
        "configuration loaded"
    );
}
