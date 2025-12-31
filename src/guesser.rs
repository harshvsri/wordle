use crate::{Color, DICTIONARY, Guess, Guesser, MAGICAL_FIRST_GUESS, PATTERNS};
use itertools::Itertools;

pub struct Naive {
    words: Vec<(&'static str, usize)>,
    patterns: Vec<[Color; 5]>,
}

impl Naive {
    pub fn new() -> Self {
        Naive {
            words: DICTIONARY
                .lines()
                .map(|l| {
                    let (k, v) = l.split_once(" ").expect("Must contain word <space> freq.");
                    (k, v.parse::<usize>().expect("Freq must be a valid number."))
                })
                .sorted_unstable_by_key(|&(_, count)| std::cmp::Reverse(count))
                .collect::<Vec<_>>(),
            patterns: PATTERNS
                .get_or_init(|| Color::patterns().collect())
                .to_owned(),
        }
    }
}

#[derive(Debug)]
struct Candidate {
    word: &'static str,
    score: f32,
}

impl Guesser for Naive {
    fn guess(&mut self, history: &[Guess]) -> &'static str {
        if let Some(last) = history.last() {
            self.words.retain(|(word, _)| last.matches(word));
        } else {
            // Default first guess
            return MAGICAL_FIRST_GUESS;
        }

        let mut best_candidate = None;
        let total_freq = self.words.iter().map(|(_, f)| f).sum::<usize>();

        let word_count = (self.words.len() / 4).max(16);
        for &(word, freq) in self.words.iter().take(word_count) {
            // [word1, word2, .., wor_n]
            // The score for any word_i is sum of score of each possible pattern we *might* see as
            // a result of guessing it, multiplied by the probability of pattern frequency.
            let mut sum = 0.0;
            let check_pattern = |pattern: &[Color; 5]| {
                let mut pattern_freq = 0;
                for (candidate, count) in &self.words {
                    let g = Guess {
                        word: word,
                        mask: *pattern,
                    };
                    if g.matches(candidate) {
                        pattern_freq += count;
                    }
                }
                if pattern_freq > 0 {
                    let p_pattern = pattern_freq as f32 / total_freq as f32;
                    sum += p_pattern * p_pattern.log2();
                    return true;
                }
                return false;
            };

            // Here we might prune the patterns
            self.patterns.retain(check_pattern);

            let p_word = freq as f32 / total_freq as f32;
            let score = -sum * p_word;
            let candidate = Candidate { word, score };
            // dbg!(&candidate);

            match &best_candidate {
                None => best_candidate = Some(candidate),
                Some(best) => {
                    if candidate.score > best.score {
                        best_candidate = Some(candidate);
                    }
                }
            }
        }

        best_candidate.expect("Must not be none at this point").word
    }
}
