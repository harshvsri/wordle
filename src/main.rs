use wordle::{ANSWERS, Wordle, algorithms::naive::Naive};

macro_rules! _mask {
    (G) => { $crate::Color::Green };
    (Y) => { $crate::Color::Yellow };
    (X) => { $crate::Color::Gray };
    ($($c:tt)+) => { [$(mask!($c)),+] };
}

fn main() {
    let w = Wordle::new();
    for answer in ANSWERS.split_whitespace().take(3) {
        let guesser = Naive::new();
        match w.play(answer, guesser) {
            Some(score) => println!("Guessed {answer} in {score} guesses."),
            None => eprintln!("Failed to guess {answer}."),
        }
    }
}
