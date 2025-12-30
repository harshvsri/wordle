pub mod algorithms;

use std::collections::HashSet;

const DICTIONARY: &'static str = include_str!("../dictionary.txt");
pub const ANSWERS: &'static str = include_str!("../answers.txt");

#[derive(Debug)]
pub struct Guess {
    pub word: &'static str,
    pub mask: [Color; 5],
}

impl Guess {
    // FIX: This is very hot funvtion and needs to be optimised.
    pub fn matches(&self, other: &str) -> bool {
        assert_eq!(self.word.len(), 5);
        assert_eq!(other.len(), 5);
        let mut used = [false; 5];

        // For the green color the other must contain the same letter at same index
        for i in 0..5 {
            if self.mask[i] == Color::Green {
                if self.word.as_bytes()[i] != other.as_bytes()[i] {
                    return false;
                }
                used[i] = true;
            }
        }

        // For yellow the word must be in the other word at any index.
        // Here we may need to track what chars have been used of the other.
        // Find the first index that sattisfies the condition and mark it as used.
        for i in 0..5 {
            let c = self.word.as_bytes()[i] as char;
            if self.mask[i] == Color::Yellow {
                if let Some((idx, _)) = other
                    .chars()
                    .enumerate()
                    .find(|&(idx, ch)| ch == c && !used[idx])
                {
                    used[idx] = true;
                } else {
                    return false;
                }
            }
        }

        // For the gray the char should not be preesnt in the unused group of words.
        for i in 0..5 {
            if self.mask[i] == Color::Gray {
                let ch = self.word.as_bytes()[i] as char;
                if other.chars().enumerate().any(|(i, c)| c == ch && !used[i]) {
                    return false;
                }
            }
        }

        true
    }
}

pub trait Guesser {
    fn guess(&mut self, history: &[Guess]) -> &'static str;
}

pub struct Wordle {
    dictionary: HashSet<&'static str>,
}

impl Wordle {
    pub fn new() -> Self {
        Wordle {
            dictionary: DICTIONARY
                .lines()
                .map(|l| {
                    l.split_once(" ")
                        .expect("Must contain word <space> freq.")
                        .0
                })
                .collect::<HashSet<_>>(),
        }
    }

    // pub fn play<G: Guesser>(&self, answer: &str, guesser: &mut G) -> Option<u8> {...}
    pub fn play<G: Guesser>(&self, answer: &str, mut guesser: G) -> Option<u8> {
        // Plays 6 rounds, where it invokes the gueseer each round.
        let mut history = Vec::new();

        // Originally wordle only allows 6 atttemps, but we can make more while fine tuning algo
        for i in 1..=32 {
            let guess = guesser.guess(&history);
            // println!("Guess[{i}] -> {guess}");
            assert!(self.dictionary.contains(guess));
            if let Some(last) = history.last()
                && guess == last.word
            {
                // This should not really happen.
                return None;
            }

            if guess == answer {
                return Some(i);
            }
            let mask = Color::compute(answer, &guess);
            history.push(Guess { word: guess, mask });
        }
        None
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Color {
    Green,
    Yellow,
    Gray,
}

impl Color {
    pub fn compute(answer: &str, guess: &str) -> [Self; 5] {
        assert_eq!(answer.len(), 5);
        assert_eq!(guess.len(), 5);
        // This will keep track of chars used in the answer.
        let mut used = [false; 5];
        let mut mask = [Color::Gray; 5];

        // A Green color is alloted if we have the char in answer and is at same index
        for (i, (a, g)) in answer.chars().zip(guess.chars()).enumerate() {
            if a == g {
                used[i] = true;
                mask[i] = Color::Green
            }
        }

        // A Yellow color is alloted if we have the char in answer but not used as Green
        for (i, c) in guess.chars().enumerate() {
            if mask[i] == Color::Green {
                continue;
            }
            if let Some((idx, _)) = answer
                .chars()
                .enumerate()
                .find(|&(idx, ch)| ch == c && !used[idx])
            {
                used[idx] = true;
                mask[i] = Color::Yellow;
            }
        }
        mask
    }

    pub fn patterns() -> impl Iterator<Item = [Self; 5]> {
        itertools::iproduct!(
            [Color::Green, Color::Yellow, Color::Gray],
            [Color::Green, Color::Yellow, Color::Gray],
            [Color::Green, Color::Yellow, Color::Gray],
            [Color::Green, Color::Yellow, Color::Gray],
            [Color::Green, Color::Yellow, Color::Gray],
        )
        .map(|(a, b, c, d, e)| [a, b, c, d, e])
    }
}
