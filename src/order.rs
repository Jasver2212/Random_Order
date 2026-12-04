use std::io;
use rand::{RngExt};

#[derive(Default)]
pub struct Order {
    id: u16,
    order_number: String,
    product_name: String,
    quantity: u16,
    price: u16,
}

pub fn initialize_order() -> Vec<Order>{
    vec![Order::default()]
}

fn generate_order_number() -> String {
    let mut rng = rand::rng();
    let num: u32 = rng.random_range(100000..999_999);
    format!("ORD-{num}")
}


fn get_product_name() -> String {
    let mut input = String::new();

    println!("---------------------");
    println!("Enter Product Name:");
    println!("---------------------");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

fn get_price() -> u16 {
    loop {
        let mut input= String::new();
    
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
        println!("---------------------");
        println!("Enter Quantity: ");
        println!("---------------------");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<u16>() {
            Ok(num) => return num,
            Err(_) => println!("Enter a valid input")
        }
    }
}

pub fn create_order(orders: &mut Vec<Order>, next_id: &mut u16) {
    let max_id = orders.iter().map(|o| o.id).max().unwrap_or(0);
    let next = max_id.saturating_add(1);

    orders.push( Order {
        id: next,
        order_number: generate_order_number(),
        price: get_price(),
        product_name: get_product_name(),
        quantity: get_quantity(),
    });
}

pub fn print_orders(orders: &Vec<Order>) {
    if orders.is_empty() {
        println!("---------------------");
        println!("There are no products");
        println!("---------------------");
    } else {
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
}

pub fn remove_order(orders: &mut Vec<Order>) {
    loop {
        let mut input = String::new();
        println!("Enter the ID of the product you want to remove:");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let id = match input.trim().parse::<u16>() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                continue;
            }
        };
        
        orders.retain(|order| order.id != id);
        break;
    }
}
