extern crate rand; // Here we are importing an External Crate called Rand. External Crates are managed under dependencies in Cargo.toml.

use std::io; //Here we initialize the Traits we are gonna utilize in the Code further.
use std::cmp::Ordering;
use rand::Rng;

fn main(){ // This is the Main Function of the Rust. The code inside this is executed.
    println!("Guess the number!"); // This is an Opening Message Player See.

    let secret_number =  rand::thread_rng().gen_range(1, 101); // We are generating a secret number that user is gonna guess. We need to keep this secret otherwise the fun of the game is gone.

    loop{ // We are Initializing a Loop. The Statement inside this block will be repeated.
        println!("Please input your guess."); // Asking Player to enter his Guess.

        let mut guess = String::new(); // Storing the Player's guess inside the variable.

        io::stdin().read_line(&mut guess) // Reading the line and storing the value in the mutable variable.
            .expect("Failed to read line"); // If we are unable to read the line this line executes and crashes the game.

        let guess: u32 = match guess.trim().parse(){ // The Guess variable stores a String but we need to match only the number. When the User presses the number and hit "Enter" the variable get's the input of the 5/n. Here we are triming the Value and removing the /n and keeping only the number. After triming the parse converts this into the number a u32 value.
            Ok(num) => num, // This Arm executes and confirms that the value got trimmed and parsed correctly.
            Err(_) => continue, // It means parsing failed (non-number, overflow, etc.). continue restarts the loop and asks again
        };

        println!("You guessed: {}", guess); // We show the Player's Guess in here. This is good for User to confirm that we got the correct input.

        match guess.cmp(&secret_number) { //Here we are actually using logic of matching the guess with secret number.
            Ordering::Less => println!("Too small!"), // If the guess is smaller than the secret number.
            Ordering::Greater => println!("Too big!"), // If the guess is bigger than the secret number.
            Ordering::Equal => { // We Player's guess is right.
                println!("You Win!"); // We Congratulate here.
                break; // And Quit the Game here.
            }
        }
    }
}