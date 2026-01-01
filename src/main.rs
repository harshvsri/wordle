use wordle::{ANSWERS, Wordle, game::Game, guesser::Naive};

fn main() {
    let w = Wordle::new();

    if let Ok(_) = std::env::var("ENGINE") {
        let count = match std::env::var("TAKE") {
            Ok(take) => take.parse::<usize>().expect("Take must be a valid number."),
            Err(_) => usize::MAX,
        };

        let (mut total_games, mut total_score) = (0, 0);
        for answer in ANSWERS.split_whitespace().take(count) {
            total_games += 1;
            let guesser = Naive::new();
            match w.play(answer, guesser) {
                Some(guess) => {
                    total_score += guess as u64;
                    println!("Guessed {answer} in {guess} guesses.")
                }
                None => eprintln!("Failed to guess {answer}."),
            }
        }
        // Can plot the distribution of the score.
        println!(
            "AVERAGE SCORE: {:.2}",
            total_score as f32 / total_games as f32
        );
        return;
    }

    Game::play_interactive(&w);
}
