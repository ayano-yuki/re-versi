use std::{env, error::Error};

use axum::http::HeaderValue;
use othello_sequence::http::{ApiState, router};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address = env::var("OTHELLO_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let origins = env::var("OTHELLO_CORS_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".into())
        .split(',')
        .map(|origin| origin.trim().parse::<HeaderValue>())
        .collect::<Result<Vec<_>, _>>()?;
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Othello API: http://{}", listener.local_addr()?);
    axum::serve(listener, router(ApiState::default(), origins))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
