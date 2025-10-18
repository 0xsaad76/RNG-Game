use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guessing Game !");

    println!("Guess the Secret Number :)");

    let secret_number: u32 = rand::rng().random_range(1..=100);

    loop {
        let mut guess: String = String::new();

        io::stdin().read_line(&mut guess).expect("Unexpected Error while reading Input.");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                continue;
            }
        }; // converts string to u32 if error occured then loop continues

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Your Guess is Very Low"),
            Ordering::Greater => println!("Your Guess is Very High"),
            Ordering::Equal => {
                println!("Your Guess 100% Right !!!");
                break;
            }
        }
    }
}
