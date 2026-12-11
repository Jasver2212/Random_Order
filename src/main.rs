use std::sync::{Arc, Mutex};

use rusqlite::Connection;

mod api;
mod database;

use api::{create_router, DbState};
use database::create_table;

#[tokio::main]
async fn main() {
    let conn = Connection::open("../database.db").expect("Failed to open database");
    create_table(&conn).expect("Failed to create orders table");

    let state: DbState = Arc::new(Mutex::new(conn));
    let app = create_router(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind address");

    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app)
        .await
        .expect("Server error");
}