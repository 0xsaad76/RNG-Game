use std::io;

fn main() {
    println!("Counter Game");

    let mut counter: i32 = 0;

    println!("Initial Counter : {}", counter);

    println!("Increment or Decrement the Number using 'up' or 'down' values : \n");

    loop {
        let mut button: String = String::new();

        io::stdin()
            .read_line(&mut button)
            .expect("Unexpected Error Happened while reading Input !");

        let input = button.trim();

        match input {
            "up" => {
                counter += 1;
                println!("Counter increased by 1.");
            }
            "down" => {
                counter -= 1;
                println!("Counter decreased by 1.");
            }
            "exit" => {
                println!("Exiting the game");
                break;
            }
            _ => {
                println!("Invalid input. Please type 'up', 'down', or 'exit'.");
                continue;
            }
        }

        println!("Current Counter : {}", &counter);
    }
}
