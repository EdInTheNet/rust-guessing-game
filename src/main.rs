use rand::Rng;
use std::cmp::Ordering;
use std::{io};

fn main() {
    println!("!------- Guess the number -------!");
    println!("please input a number between 1 and 100");
    let random_number: u32 = rand::rng().random_range(1..100);

    loop {
        let guess: u32 = input_answer();
        let percent: f32 = percent_away_from(guess, random_number);
        let result: GuessResults = check_result(guess, random_number);

        print_result(&result, percent);
        if matches!(result, GuessResults::Correct) {
            break;
        }
    }
}

fn input_answer() -> u32 {
    loop {
        let mut guess: String = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        if let Ok(num) = guess.trim().parse() {
            return num;
        }
        println!("Please enter a valid number");
    }
}

fn percent_away_from(guess: u32, random_number: u32) -> f32 {
    let differenz = (guess as i32 - random_number as i32).abs() as f32;
     (differenz / random_number as f32) * 100.0
}

fn check_result(guess: u32, random_number: u32) -> GuessResults {
    match guess.cmp(&random_number) {
        Ordering::Less => GuessResults::TooLow,
        Ordering::Greater => GuessResults::TooHigh,
        Ordering::Equal => GuessResults::Correct,
    }
}

fn print_result(result: &GuessResults, percent: f32) {
    match result {
        GuessResults::TooLow => println!("Too low! you are {:.0}% away", percent),
        GuessResults::TooHigh => println!("Too high! you are {:.0}% away", percent),
        GuessResults::Correct => println!("!CORRECT, YOU WIN!"),
    }
}
enum GuessResults {
    TooLow,
    TooHigh,
    Correct,
}