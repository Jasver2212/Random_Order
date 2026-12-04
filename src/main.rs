use std::io;
use rusqlite::Connection;

mod database;
mod order;

use database::create_table;
use order::{create_order, print_orders, remove_order};

fn main() {
    let conn = Connection::open("../database.db").expect("Failed to open database");
    create_table(&conn).expect("Failed to create orders table");

    let mut input = String::new();

    loop {
        println!("---------------------");
        println!("1) Add a product");
        println!("2) Remove a product");
        println!("3) Print all products");
        println!("4) Quit");
        println!("---------------------");

        let choice: i32 = loop {
            input.clear();

            io::stdin()
                .read_line(&mut input)
                .expect("Error reading line");

            match input.trim().parse::<i32>() {
                Ok(num) => break num,
                Err(_) => println!("Enter a valid number"),
            }
        };

        match choice {
            1 => create_order(&conn),
            2 => remove_order(&conn),
            3 => print_orders(&conn),
            4 => break,
            _ => println!("Enter 1-4"),
        }
    }

    println!("End of program.");
}