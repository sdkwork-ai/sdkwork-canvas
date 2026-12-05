use sqlx::PgPool;

/// PostgreSQL canvas schema, installed from the repository's governed baseline.
///
/// Canvas is a **server** module: its authoritative persistence is PostgreSQL,
/// exactly as `database/database.manifest.json` declares (`engines: ["postgres"]`).
/// This crate previously shipped `sqlite_core.sql` and installed it through an
/// `sqlx::AnyPool`, so a deployed canvas could come up on a SQLite file while the
/// manifest, the DDL baseline and every other module said PostgreSQL. That is the
/// same defect class removed from sdkwork-drive: a server runtime that accepts a
/// file database cannot be replicated, cannot be backed up consistently, and
/// silently forks a tenant's data per replica.
///
/// The baseline lives with the other governed database assets so drift checks and
/// the migration lifecycle see exactly what the runtime installs.
pub const POSTGRES_CORE_SQL: &str =
    include_str!("../../../database/ddl/baseline/postgres/0001_canvas_baseline.sql");

pub async fn install_postgres_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(POSTGRES_CORE_SQL).execute(pool).await?;
    assert_canvas_page_current_drive_version_schema(pool).await?;
    Ok(())
}

/// Verify the drive-version projection columns exist and are NOT NULL.
///
/// Canvas pages reference a Drive-backed version, so a schema that permits null
/// version columns would allow a page that can never resolve its content. This
/// check is a contract assertion, not a migration: a database missing the columns
/// must be repaired through the governed migration path.
async fn assert_canvas_page_current_drive_version_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut incompatible_columns = Vec::new();
    for required_column in ["current_drive_version_id", "current_drive_version_no"] {
        let is_not_null: Option<bool> = sqlx::query_scalar(
            "SELECT (is_nullable = 'NO')
               FROM information_schema.columns
              WHERE table_schema = current_schema()
                AND table_name = 'canvas_page'
                AND column_name = $1",
        )
        .bind(required_column)
        .fetch_optional(pool)
        .await?;

        if is_not_null != Some(true) {
            incompatible_columns.push(format!("canvas_page.{required_column}"));
        }
    }

    if incompatible_columns.is_empty() {
        return Ok(());
    }

    Err(sqlx::Error::Protocol(format!(
        "incompatible SDKWork Canvas postgres schema: {} must be NOT NULL; run a Drive-backed page version migration/backfill before installing the current schema",
        incompatible_columns.join(", ")
    )))
}
