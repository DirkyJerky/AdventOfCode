use std::ops::Range;

pub struct PasswordBuilder {
    sequence: Vec<char>,
}

impl PasswordBuilder {
    pub fn new(seed: String) -> Self {
        Self {
            sequence: seed.chars().collect(),
        }
    }

    pub fn windows(&self) -> impl Iterator<Item = (Range<usize>, Range<usize>)> {
        let mut tail_index = Some(self.sequence.len());
        (0..).into_iter().map_while(move |step| {
            let Some(tail_idx) = tail_index else {
                return None;
            };
            let len = step + 1;
            let first_range = step..(step + len);
            let second_range = tail_idx..(tail_idx + len);
            tail_index = tail_idx.checked_add(len);
            Some((first_range, second_range))
        })
    }

    pub fn get_char(&self, at: usize) -> char {
        let mut idx = at;

        let windows = self
            .windows()
            .take_while(|(_, range)| range.start <= at)
            .collect::<Vec<_>>();

        while idx >= self.sequence.len() {
            let (source, destination) = windows
                .iter()
                .find(|(_, range)| range.contains(&idx))
                .unwrap();

            idx = source.end - 1 - (idx - destination.start);
        }

        self.sequence[idx]
    }

    pub fn get_string(&self, start: usize, length: usize) -> String {
        (start..(start + length))
            .map(|idx| self.get_char(idx))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good() {
        let builder = PasswordBuilder::new("ab".to_owned());
        assert_eq!(builder.get_string(0, 2), "ab".to_owned());
        assert_eq!(builder.get_string(0, 3), "aba".to_owned());
        assert_eq!(builder.get_string(0, 5), "abaab".to_owned());
        assert_eq!(builder.get_string(0, 8), "abaabbaa".to_owned());
        assert_eq!(builder.get_string(0, 12), "abaabbaaabba".to_owned());
    }
}
