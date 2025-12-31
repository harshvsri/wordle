pub mod guesser;
pub mod macros;

use std::{cell::OnceCell, collections::HashSet};

pub const ANSWERS: &'static str = include_str!("../answers.txt");
const DICTIONARY: &'static str = include_str!("../dictionary.txt");
const WORD_LEN: usize = 5;
const MAX_ATTEMPTS: u8 = 32;
const MAGICAL_FIRST_GUESS: &'static str = "tares";
const PATTERNS: OnceCell<Vec<[Color; 5]>> = OnceCell::new();

#[derive(Debug)]
pub struct Guess {
    pub word: &'static str,
    pub mask: [Color; 5],
}

impl Guess {
    pub fn matches(&self, other: &str) -> bool {
        // If guess G gives mask M against the answer A,
        // Then guess G* should also give mask M againt the answer G.
        return Color::compute(other, self.word) == self.mask;
    }

    //  BUG: This implementation is not correct needs some fix later.
    pub fn __matches__(&self, other: &str) -> bool {
        assert_eq!(self.word.len(), WORD_LEN);
        assert_eq!(other.len(), WORD_LEN);
        // This will keep track of chars used in the other.
        let mut used = [false; WORD_LEN];

        // For the green color the other must contain the same letter at same index
        for i in 0..WORD_LEN {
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
        for i in 0..WORD_LEN {
            if self.mask[i] == Color::Yellow {
                let c = self.word.as_bytes()[i];

                if let Some((idx, _)) = other
                    .bytes()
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
        for i in 0..WORD_LEN {
            if self.mask[i] == Color::Gray {
                let c = self.word.as_bytes()[i];

                if other
                    .bytes()
                    .enumerate()
                    .any(|(idx, ch)| ch == c && !used[idx])
                {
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
        for i in 1..=MAX_ATTEMPTS {
            let guess = guesser.guess(&history);
            assert!(self.dictionary.contains(guess));

            if let Some(last) = history.last()
                && guess == last.word
            {
                // We are repeating the guess, which should not really happen.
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
        assert_eq!(answer.len(), WORD_LEN);
        assert_eq!(guess.len(), WORD_LEN);

        let (answer, guess) = (answer.as_bytes(), guess.as_bytes());
        let mut mask = [Color::Gray; WORD_LEN];
        let mut counts = [0u8; 128];
        for &b in answer {
            counts[b as usize] += 1;
        }

        // A Green color is alloted if we have the char in answer and is at same index
        for i in 0..WORD_LEN {
            if answer[i] == guess[i] {
                counts[answer[i] as usize] -= 1;
                mask[i] = Color::Green
            }
        }

        // A Yellow color is alloted if we have the char in answer but not used as Green
        for i in 0..WORD_LEN {
            if mask[i] == Color::Green {
                continue;
            }

            let idx = guess[i] as usize;
            if counts[idx] > 0 {
                mask[i] = Color::Yellow;
                counts[idx] -= 1;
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
