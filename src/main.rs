use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    // println!("The secret number is {secret_number}");
    println!("Guess the number!!");

    loop {
        println!("Enter your number");
        let mut guessed_number: String = String::new();

        io::stdin()
            .read_line(&mut guessed_number)
            .expect("failed to read line");

        let guessed_number: u32 = match guessed_number.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed, {}", guessed_number);

        match guessed_number.cmp(&secret_number) {
            Ordering::Less => println!("Your guess was too low"),
            Ordering::Greater => println!("Your guess was too high"),
            Ordering::Equal => println!("You guessed correctly!!"),
        }
    }
}
