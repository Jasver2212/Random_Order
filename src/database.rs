use rusqlite::{params, Connection, Result};

#[derive(Debug, Clone)]
pub struct OrderRow {
    pub id: i64,
    pub order_number: String,
    pub product_name: String,
    pub quantity: i64,
    pub price: i64,
}

pub fn create_table(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS orders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            order_number TEXT NOT NULL,
            product_name TEXT NOT NULL,
            quantity INTEGER NOT NULL CHECK (quantity >= 0),
            price INTEGER NOT NULL CHECK (price >= 0)
        )",
        [],
    )?;

    Ok(())
}

pub fn add_order(
    conn: &Connection,
    order_number: &str,
    product_name: &str,
    quantity: u16,
    price: u16,
) -> Result<()> {
    conn.execute(
        "INSERT INTO orders (order_number, product_name, quantity, price)
         VALUES (?1, ?2, ?3, ?4)",
        params![order_number, product_name, quantity, price],
    )?;

    Ok(())
}

pub fn get_all_orders(conn: &Connection) -> Result<Vec<OrderRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, order_number, product_name, quantity, price
         FROM orders
         ORDER BY id ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(OrderRow {
            id: row.get(0)?,
            order_number: row.get(1)?,
            product_name: row.get(2)?,
            quantity: row.get(3)?,
            price: row.get(4)?,
        })
    })?;

    let mut orders = Vec::new();
    for order in rows {
        orders.push(order?);
    }

    Ok(orders)
}

pub fn delete_order_by_id(conn: &Connection, id: i64) -> Result<usize> {
    conn.execute("DELETE FROM orders WHERE id = ?1", params![id])
}