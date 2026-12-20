mod http;
mod oidc;
mod session;

use std::{env, io, net::SocketAddr, time::Duration};

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

#[tokio::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt().json().init();

    let mut arguments = env::args_os().skip(1);
    let migrate = match (arguments.next(), arguments.next()) {
        (None, None) => false,
        (Some(command), None) if command == "migrate" => true,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Usage: medproof-api [migrate]",
            ));
        }
    };
    let database_url = env::var("DATABASE_URL")
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "DATABASE_URL is required"))?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy(&database_url)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Invalid DATABASE_URL"))?;

    if migrate {
        MIGRATOR
            .run(&pool)
            .await
            .map_err(|_| io::Error::other("Database migration failed"))?;
        tracing::info!("Database migrations are current");
        return Ok(());
    }

    let bind_address: SocketAddr = env::var("MEDPROOF_BIND_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
        .parse()
        .map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "Invalid MEDPROOF_BIND_ADDRESS")
        })?;
    let listener = TcpListener::bind(bind_address).await?;
    tracing::info!(address = %listener.local_addr()?, "API listening");
    let verifier = oidc::Verifier::from_env()?;
    let sessions = session::SessionProvider::from_env()?;
    axum::serve(listener, http::router(pool, verifier, sessions))
        .with_graceful_shutdown(shutdown_signal())
        .await
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("SIGTERM handler must be registered");
        tokio::select! {
            result = tokio::signal::ctrl_c() => result.expect("SIGINT handler must be registered"),
            _ = terminate.recv() => {}
        }
    }

    #[cfg(not(unix))]
    tokio::signal::ctrl_c()
        .await
        .expect("Ctrl-C handler must be registered");
}
