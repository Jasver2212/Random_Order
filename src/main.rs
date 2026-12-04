mod order;
use order::*;

use std::io;

fn main() {
    let mut order = initialize_order();

    let mut input = String::new();

    let mut next_id: u16 = 0;
    
    loop {
        println!("---------------------");
        println!("1) Add a product");
        println!("2) Remove a product");
        println!("3) Print all products");
        println!("4) Quit");
        println!("---------------------");

        let num: i32 = loop {
            input.clear();
        
            io::stdin()
                .read_line(&mut input)
                .expect("Error reading line");
    
            match input.trim().parse::<i32>() {
                Ok(num) => break num,
                Err(_) => {
                    println!("Error");
                }
            }
        };

        if num == 1 {
            create_order(&mut order, &mut next_id);
        } else if num == 2 {
            remove_order(&mut order);
        } else if num == 3 {
            print_orders(&order);
        } else if num == 4 {
            break;
        } else {
            println!("Enter 1-3");
        }
    }

    println!("End of program.");
}