use crate::{Color, DICTIONARY, Guess, Guesser, MAGICAL_FIRST_GUESS};

pub struct Naive {
    words: Vec<(&'static str, usize)>,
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
                .collect::<Vec<_>>(),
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

        for (word, _) in &self.words {
            // [word1, word2, .., wor_n]
            // The score for any word_i is sum of score of each possible pattern we *might* see as
            // a result of guessing it, multiplied by the probability of pattern frequency.
            let mut sum = 0.0;
            for pattern in Color::patterns() {
                let mut pattern_freq = 0;
                for (candidate, count) in &self.words {
                    let g = Guess {
                        word: word,
                        mask: pattern,
                    };
                    if g.matches(candidate) {
                        pattern_freq += count;
                    }
                }
                if pattern_freq > 0 {
                    let p_pattern = pattern_freq as f32 / total_freq as f32;
                    sum += p_pattern * p_pattern.log2();
                }
            }

            // let p_word = freq as f32 / total_freq as f32;
            // let score = 0.0 - (p_word * p_word.log2());
            let score = -sum;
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
