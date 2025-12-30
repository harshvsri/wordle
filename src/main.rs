use wordle::{ANSWERS, Wordle, guesser::Naive};

macro_rules! _mask {
    (G) => { $crate::Color::Green };
    (Y) => { $crate::Color::Yellow };
    (X) => { $crate::Color::Gray };
    ($($c:tt)+) => { [$(mask!($c)),+] };
}

fn main() {
    let count = match std::env::var("TAKE") {
        Ok(take) => take.parse::<usize>().expect("Take must be a valid number."),
        Err(_) => usize::MAX,
    };

    let w = Wordle::new();
    for answer in ANSWERS.split_whitespace().take(count) {
        let guesser = Naive::new();
        match w.play(answer, guesser) {
            Some(score) => println!("Guessed {answer} in {score} guesses."),
            None => eprintln!("Failed to guess {answer}."),
        }
    }
}
