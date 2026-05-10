/*https://rust-book.cs.brown.edu/ch02-00-guessing-game-tutorial.html

                The Rust Programming Language
                Programming a Guessing Game

    Notice the use of use of flush():
    io::stdout().flush().expect("No se pudo limpiar stdout");


*/

use rand::Rng;
use std::cmp::Ordering;
use std::io;
use std::io::Write;

fn main() {
    println!("\nAdivina el número");
    let secret_number = rand::thread_rng().gen_range(1..100);
    println!("The secret number is: {secret_number}");
    loop {
        print!("Ingresa tu guess: ");
        io::stdout().flush().expect("No se pudo limpiar stdout");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        println!("You guessed: {guess}");
        println!("Ingresaste el numero {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Corto"),

            Ordering::Greater => println!("Largo"),
            Ordering::Equal => {
                println!("Bingo");
                break;
            }
        }
    }
    println!("");
    println!("");
    /* file:///Users/jorgefossati/rust/RustBook/chap2/target/doc/chap2/index.html */
}
