use std::io;
fn main() {
    println!("Welcome to the guessing game!!!😍😍😍😍😍😍");
    loop {
        println!("Please input your guess / aur type quit to exit game,Thanks.");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        if guess.trim().to_lowercase() == "quit" {
            println!("Good luck! you play well");
            break;
        }
        println!("you guessed: {}🤪🤪🤪", guess.trim());

        println!(
            "Thanks for playing but if you want to play more please choose one of these Yes / NO"
        );
                let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line");

        if choice.trim().to_lowercase() == "no" {
            println!("you choose NO, game closed");
            break;
        } else if choice.trim().to_lowercase() != "yes" {
            println!("invalid choice,exiting game");
            break;
        }
    }
}

