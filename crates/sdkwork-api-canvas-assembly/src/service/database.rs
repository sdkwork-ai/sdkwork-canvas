use sqlx::postgres::PgPoolOptions;

use sdkwork_canvas_pages_repository_sqlx::canvas_store::SqlCanvasStore;
use sdkwork_canvas_pages_repository_sqlx::install_postgres_schema;
use sdkwork_canvas_pages_service::service::CanvasPagesService;

use super::drive_port::CanvasApiDrivePort;

/// Assemble the Canvas service on the authoritative PostgreSQL database.
///
/// Canvas is a server module and this assembly is its server entrypoint, so it
/// has exactly one database profile: the workspace PostgreSQL one. It previously
/// inspected `SDKWORK_DATABASE_SQLITE_URL` and, when present, resolved a
/// client-local SQLite store instead — which let one process decide its own
/// persistence engine at runtime. That branch is gone:
///
/// * the manifest declares `engines: ["postgres"]`, so a SQLite branch contradicted
///   the module's own contract;
/// * a gateway replica on a SQLite file cannot be replicated, cannot share writes
///   with a sibling replica, and cannot be backed up on the same schedule as the
///   rest of the tenant's data;
/// * `DATABASE_SPEC.md` §3.1 requires a server runtime to *reject* a SQLite
///   configuration rather than translate it.
///
/// A client application that wants a local canvas cache does so in its own client
/// module; it does not steer a server boot.
pub async fn assemble_canvas_service_from_env(
) -> Result<CanvasPagesService<SqlCanvasStore, CanvasApiDrivePort>, String> {
    let config = sdkwork_database_config::DatabaseConfig::from_env("canvas")
        .map_err(|error| format!("resolve Canvas Database config failed: {error}"))?;

    // `from_env` already rejects a `sqlite:` URL and `SDKWORK_DATABASE_ENGINE=sqlite`
    // as configuration errors, so reaching this point means a verified PostgreSQL
    // profile. The explicit engine check below keeps that guarantee local to this
    // assembly, so a future config change cannot silently downgrade the store.
    if config.engine != sdkwork_database_config::DatabaseEngine::Postgres {
        return Err(
            "Canvas requires the PostgreSQL workspace profile; a client-local SQLite database is not a server database"
                .to_string(),
        );
    }

    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(config.acquire_timeout())
        .idle_timeout(config.idle_timeout())
        .max_lifetime(config.max_lifetime())
        .connect(&config.url)
        .await
        .map_err(|error| format!("connect Canvas Database failed: {error}"))?;
    install_postgres_schema(&pool)
        .await
        .map_err(|error| format!("install canvas schema failed: {error}"))?;

    // MODULE_SPEC.md §4.2: the Drive port is resolved once, at startup, so a
    // missing split-deployment endpoint or host pool aborts the boot instead of
    // failing the first page request.
    let drive_port = CanvasApiDrivePort::from_env()
        .map_err(|error| format!("initialize Canvas Drive port failed: {error}"))?;

    Ok(CanvasPagesService::new(
        SqlCanvasStore::new(pool),
        drive_port,
    ))
}
