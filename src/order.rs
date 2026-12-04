use std::io;
use rand::RngExt;
use rusqlite::Connection;

use crate::database::{add_order, delete_order_by_id, get_all_orders};

fn generate_order_number() -> String {
    let mut rng = rand::rng();
    let num: u32 = rng.random_range(100_000..=999_999);
    format!("ORD-{num}")
}

fn get_product_name() -> String {
    loop {
        let mut input = String::new();

        println!("---------------------");
        println!("Enter Product Name:");
        println!("---------------------");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let trimmed = input.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }

        println!("Product name cannot be empty.");
    }
}

fn get_price() -> u16 {
    loop {
        let mut input = String::new();

        println!("---------------------");
        println!("Enter Product Price:");
        println!("---------------------");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<u16>() {
            Ok(num) => return num,
            Err(_) => println!("Enter a valid input"),
        }
    }
}

fn get_quantity() -> u16 {
    loop {
        let mut input = String::new();

        println!("---------------------");
        println!("Enter Quantity:");
        println!("---------------------");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<u16>() {
            Ok(num) => return num,
            Err(_) => println!("Enter a valid input"),
        }
    }
}

pub fn create_order(conn: &Connection) {
    let order_number = generate_order_number();
    let product_name = get_product_name();
    let quantity = get_quantity();
    let price = get_price();

    match add_order(conn, &order_number, &product_name, quantity, price) {
        Ok(()) => println!("Order Added Successfully ({order_number})"),
        Err(e) => eprintln!("Error adding order: {e}"),
    }
}

pub fn print_orders(conn: &Connection) {
    match get_all_orders(conn) {
        Ok(orders) if orders.is_empty() => {
            println!("---------------------");
            println!("There are no products");
            println!("---------------------");
        }
        Ok(orders) => {
            for order in orders {
                println!("---------------------");
                println!("ID          : {}", order.id);
                println!("Order Number: {}", order.order_number);
                println!("Product Name: {}", order.product_name);
                println!("Quantity    : {}", order.quantity);
                println!("Price       : {}", order.price);
                println!("---------------------");
            }
        }
        Err(e) => eprintln!("Failed to load orders: {e}"),
    }
}

pub fn remove_order(conn: &Connection) {
    loop {
        let mut input = String::new();

        println!("Enter the ID of the product you want to remove:");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let id = match input.trim().parse::<i64>() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                continue;
            }
        };

        match delete_order_by_id(conn, id) {
            Ok(0) => println!("No order found with ID {id}"),
            Ok(_) => println!("Order {id} removed"),
            Err(e) => eprintln!("Failed to remove order: {e}"),
        }

        break;
    }
}