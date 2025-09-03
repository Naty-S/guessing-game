use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    let secrect_number: u32 = rand::rng().random_range(1..=100); // 1-100, or 1..101
    
    'guess_number: loop { // labeled loop
        let mut guess = String::new();
        println!("Enter your guess number:");
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
    
        println!("Guess is {}", guess);
    
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(err) => {println!("Error {}, but keep going", err); 0},
        };

        match guess.cmp(&secrect_number) {
            Ordering::Greater => println!("Too big"),
            Ordering::Less => println!("Too small"),
            Ordering::Equal => {println!("You win!"); break 'guess_number;},
        }
    }
}
