//! Database initialisation — runs embedded SQL migrations on startup
//! if the expected tables do not yet exist.

use tokio_postgres::NoTls;

/// Authenticate an active user against the database's bcrypt password hash.
pub async fn authenticate_user(
    database_url: &str,
    username: &str,
    password: &str,
) -> Result<bool, tokio_postgres::Error> {
    let (client, connection) = tokio_postgres::connect(database_url, NoTls).await?;
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            tracing::error!("database connection error: {e}");
        }
    });

    let row = client
        .query_opt(
            "SELECT 1 FROM users WHERE username = $1 AND is_active \
             AND password_hash = crypt($2, password_hash)",
            &[&username, &password],
        )
        .await?;
    Ok(row.is_some())
}

/// SQL init scripts, embedded at compile time and executed in order.
const INIT_SCRIPTS: &[(&str, &str)] = &[
    (
        "01-extensions-roles",
        include_str!("../db/01-extensions-roles.sql"),
    ),
    ("02-tables", include_str!("../db/02-tables.sql")),
    ("03-indexes", include_str!("../db/03-indexes.sql")),
    ("04-functions", include_str!("../db/04-functions.sql")),
    ("05-triggers", include_str!("../db/05-triggers.sql")),
    ("06-grants", include_str!("../db/06-grants.sql")),
    ("07-seed", include_str!("../db/07-seed.sql")),
];

/// Connect to the database and run all init scripts if the `users` table
/// does not exist yet (i.e. fresh database).
pub async fn ensure_schema(database_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (client, connection) = tokio_postgres::connect(database_url, NoTls).await?;

    // Drive the connection in the background.
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            tracing::error!("database connection error: {e}");
        }
    });

    // Check whether the schema already exists by looking for the `users` table.
    let row = client
        .query_one(
            "SELECT EXISTS (
                SELECT 1 FROM information_schema.tables
                WHERE table_schema = 'public' AND table_name = 'users'
            )",
            &[],
        )
        .await?;

    let tables_exist: bool = row.get(0);

    if tables_exist {
        tracing::info!("database schema already initialised — skipping migrations");
        return Ok(());
    }

    tracing::info!("database schema not found — running init scripts");

    for (name, sql) in INIT_SCRIPTS {
        tracing::info!("running {name}");
        client.batch_execute(sql).await.map_err(|e| {
            tracing::error!("failed to run {name}: {e}");
            e
        })?;
    }

    tracing::info!("database initialisation complete");
    Ok(())
}
