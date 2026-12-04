use crate::error::PuzzleError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug)]
pub struct ColorConvertError(pub char);

impl TryFrom<char> for Color {
    type Error = ColorConvertError;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => return Err(ColorConvertError(value)),
        })
    }
}

pub struct BrokenBarcode {
    chars: Vec<Option<Color>>,
}

impl BrokenBarcode {
    pub fn new(value: String) -> Result<Self, PuzzleError> {
        let chars = value
            .chars()
            .map(|chr| match chr {
                '?' => Ok(None),
                _ => Color::try_from(chr)
                    .map(|color| Some(color))
                    .map_err(|err| {
                        PuzzleError::InvalidInput(format!(
                            "Invalid character in barcode: {}",
                            err.0
                        ))
                    }),
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(BrokenBarcode { chars })
    }

    pub fn smallest_matching_pattern(&self) -> usize {
        'outer: for pattern_size in 1..=self.chars.len() {
            let mut pattern: Vec<Option<Color>> = vec![None; pattern_size];

            let mut pattern_idx: usize = 0;

            for maybe_color in self.chars.iter() {
                if let Some(color) = maybe_color {
                    let maybe_pattern_color = pattern.get_mut(pattern_idx).unwrap();

                    match maybe_pattern_color {
                        None => *maybe_pattern_color = Some(*color),
                        Some(pattern_color) => {
                            if pattern_color != color {
                                continue 'outer;
                            }
                        }
                    }
                }

                pattern_idx += 1;
                if pattern_idx >= pattern_size {
                    pattern_idx = 0;
                }
            }

            return pattern_size;
        }

        panic!("Should have exited")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good() {
        let expected: [(&str, usize); _] = [
            ("r", 1),
            ("rrr", 1),
            ("rbr", 2),
            ("r??", 1),
            ("r?g", 3),
            ("rg?", 2),
            (
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
                16,
            ),
        ];

        for (str, smallest_repeating_pattern) in expected {
            assert_eq!(
                BrokenBarcode::new(str.to_owned())
                    .unwrap()
                    .smallest_matching_pattern(),
                smallest_repeating_pattern
            );
        }
    }
}
