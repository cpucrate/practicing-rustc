use std::io;
use rand::Rng;
fn main() {
    println!("Welcome to Secret Guessing game");
    let secret_number = rand::thread_rng() .gen_range(1..=1000);
    println!("The magic secret number is {secret_number}");
    println!("please input your guess");
    let mut guess = String::new();
    io::stdin()
    .read_line(&mut guess)
     .expect("failed to read please retry.");
    println!("you guessed {guess}");
}
 