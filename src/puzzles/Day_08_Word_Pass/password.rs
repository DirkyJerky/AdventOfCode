pub struct PasswordBuilder {
    sequence: Vec<char>,
    substr_idx: usize,
}

impl PasswordBuilder {
    pub fn new(seed: String) -> Self {
        Self {
            sequence: seed.chars().collect(),
            substr_idx: 0,
        }
    }

    pub fn iterate_append(&mut self) {
        let new_substr: Vec<char> = self.sequence.as_slice()
            [(self.substr_idx)..(self.substr_idx + self.substr_idx + 1)]
            .iter()
            .rev()
            .copied()
            .collect();

        self.substr_idx += 1;
        self.sequence.extend(new_substr.into_iter())
    }

    pub fn build_to_length(&mut self, length: usize) {
        while self.sequence.len() < length {
            self.iterate_append();
        }
    }

    pub fn build_and_get(&mut self, start: usize, length: usize) -> String {
        self.build_to_length(start + length);
        self.sequence.as_slice()[start..(start + length)]
            .iter()
            .copied()
            .collect()
    }

    #[allow(dead_code)]
    pub(super) fn buffer(&self) -> String {
        self.sequence.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good() {
        let mut builder = PasswordBuilder::new("ab".to_owned());
        let expected = ["aba", "abaab", "abaabbaa", "abaabbaaabba"];
        for expect in expected {
            builder.iterate_append();
            assert_eq!(builder.buffer(), expect.to_owned())
        }
    }
}
