use crate::{ANSWERS, Color, EMPTY_OUTLINE, Guess, MAX_INTERACTIVE_ATTEMPTS, RESET, Wordle};
use std::{
    io::Write,
    panic,
    time::{SystemTime, UNIX_EPOCH},
};

pub struct Game;

impl Game {
    pub fn play_interactive(wordle: &Wordle) {
        let answer = ANSWERS
            .split_whitespace()
            .nth(Self::random_index())
            .expect("Answer must not be empty, it should have been chosen randomly by now.");
        let mut history = Vec::new();

        Game::render(&history);
        for _ in 1..=MAX_INTERACTIVE_ATTEMPTS {
            let guess = Self::guess(wordle, &history).leak();
            let mask = Color::compute(answer, &guess);
            history.push(Guess { word: guess, mask });
            Self::render(&history);

            if guess == answer {
                break;
            }
        }

        println!("Correct Answer: {}{}", "\x1b[1m", answer.to_uppercase(),);
    }

    fn random_index() -> usize {
        let max = ANSWERS.split_whitespace().count();

        let start = SystemTime::now();
        let since_the_epoch = start
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards");

        let mut seed = since_the_epoch.as_nanos() as u64;

        // A simple "Xorshift" algorithm to mix the bits up
        // (This makes the number feel more random than just using time directly)
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;

        (seed as usize) % max
    }

    fn padding() -> (usize, usize) {
        if let Some((width, height)) = term_size::dimensions() {
            const CONTENT_WIDTH: usize = 29;
            const CONTENT_HEIGHT: usize = 21;
            let x_pad = if width > CONTENT_WIDTH {
                (width - CONTENT_WIDTH) / 2
            } else {
                0
            };

            let y_pad = if height > CONTENT_HEIGHT {
                (height - CONTENT_WIDTH) / 2
            } else {
                0
            };

            return (x_pad, y_pad);
        }
        panic!("Unable to get the terminal info.");
    }

    fn guess(wordle: &Wordle, history: &[Guess]) -> String {
        let input = std::io::stdin();
        let mut buf = String::new();
        let (x_pad, _) = Game::padding();

        loop {
            print!("{}Your Guess 🤔 ", " ".repeat(x_pad));
            let _ = std::io::stdout().flush();

            if let Err(_) = input.read_line(&mut buf) {
                panic!("Failed to read input.");
            }

            let s = buf.trim();
            if wordle.valid_guess(s) && !history.iter().any(|h| h.word == s) {
                return s.to_lowercase().to_string();
            }
            println!("Either word is not allowed or been used already, Try something different");
            buf.clear();
        }
    }

    fn render(history: &[Guess]) {
        print!("\x1b[2J\x1b[1;1H");

        let (x, y) = Game::padding();
        println!("{}", "\n".repeat(y));
        let pad = " ".repeat(x);
        println!("\n{}{}    W O R D L E   G A M E\n", pad, "\x1b[1m");

        for row in 0..6 {
            let current_guess = history.get(row);

            // --- Slice 1: Top Borders ---
            print!("{}", pad);
            for i in 0..5 {
                if let Some(g) = current_guess {
                    print!("{}╭───╮{}", g.mask[i].to_ansi(), RESET);
                } else {
                    print!("{}╭───╮{}", EMPTY_OUTLINE, RESET);
                }
                if i < 4 {
                    print!(" ");
                }
            }
            println!();

            // --- Slice 2: Content ---
            print!("{}", pad);
            for i in 0..5 {
                if let Some(g) = current_guess {
                    let char = g.word.chars().nth(i).unwrap_or(' ');
                    print!(
                        "{}│ {} │{}",
                        g.mask[i].to_ansi(),
                        char.to_uppercase(),
                        RESET
                    );
                } else {
                    print!("{}│   │{}", EMPTY_OUTLINE, RESET);
                }
                if i < 4 {
                    print!(" ");
                }
            }
            println!();

            // --- Slice 3: Bottom Borders ---
            print!("{}", pad);
            for i in 0..5 {
                if let Some(g) = current_guess {
                    print!("{}╰───╯{}", g.mask[i].to_ansi(), RESET);
                } else {
                    print!("{}╰───╯{}", EMPTY_OUTLINE, RESET);
                }
                if i < 4 {
                    print!(" ");
                }
            }
            println!();
        }
    }
}
