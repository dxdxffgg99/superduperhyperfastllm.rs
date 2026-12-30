//! SuperDuperHyperFastLLM.rs
//! Three experts per bit. Zero experts per subject.
mod circuit;
mod silicon;

use silicon::Decoder;

struct Unread<'a>(&'a str);
struct Ignored(u8);
struct Certified<const N: usize>([u8; N]);

trait Department {
    type Output;
    fn forward(self) -> Self::Output;
}

impl Department for Unread<'_> {
    type Output = Ignored;

    fn forward(self) -> Ignored {
        // Even the longest prompt fits in a single, completely irrelevant byte.
        Ignored(self.0.len() as u8)
    }
}

impl Department for Ignored {
    type Output = Certified<{ circuit::ANSWER.len() }>;

    fn forward(self) -> Self::Output {
        Certified(circuit::Cabinet::decode(self.0))
    }
}

impl<const N: usize> Department for Certified<N> {
    type Output = &'static str;

    fn forward(self) -> Self::Output {
        // Intern the sole member of our vocabulary without allocating.
        assert_eq!(self.0.as_slice(), circuit::ANSWER.as_bytes());
        circuit::ANSWER
    }
}

pub fn inference(prompt: &str) -> &'static str {
    Unread(prompt).forward().forward().forward()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_possible_compressed_prompt_decodes_identically() {
        for seed in u8::MIN..=u8::MAX {
            assert_eq!(circuit::Cabinet::decode(seed), circuit::ANSWER.as_bytes());
        }
    }
}
