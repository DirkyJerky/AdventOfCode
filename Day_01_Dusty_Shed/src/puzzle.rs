use std::collections::HashMap;

use crate::error::PuzzleError::{self, Invalid};

/// A frequency bucket, with ordering and equality based on the `count` and not the `value`
#[derive(Clone, Copy, Hash)]
struct Frequencies {
    value: u32,
    count: usize,
}

impl PartialEq for Frequencies {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Eq for Frequencies {}

impl PartialOrd for Frequencies {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Frequencies {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

/// Solve the puzzle!
///
/// Part 1:  Collect all the values into a frequency map, and return the 3 most frequent values multiplied together
/// Part 2:  Do the same for the 3 least frequent values
pub(crate) fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let numbers: Vec<u32> = input
        .into_iter()
        .map(|line| line.trim().parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;

    println!(
        "Found input with {} lines.  Will solve, I promise!",
        numbers.len(),
    );

    let mut map: HashMap<u32, usize> = HashMap::new();

    for num in numbers {
        *map.entry(num).or_insert(0) += 1
    }

    let mut frequencies = map
        .into_iter()
        .map(|(value, count)| Frequencies { value, count })
        .collect::<Vec<_>>();

    frequencies.sort();

    let three_most_common = frequencies.iter().rev().take(3).collect::<Vec<_>>();

    let [first_common, second_common, third_common] = three_most_common.as_slice() else {
        return Err(Invalid(format!(
            "Expected 3 or more distinct input values, found {}",
            frequencies.len()
        )));
    };

    let first_common = first_common.value as u64;
    let second_common = second_common.value as u64;
    let third_common = third_common.value as u64;

    println!(
        "Three most common ids are {}, {}, and {}.  Mulitplied together, equals {}",
        first_common,
        second_common,
        third_common,
        first_common * second_common * third_common
    );

    let three_least_common = frequencies.iter().take(3).collect::<Vec<_>>();

    let [first_uncommon, second_uncommon, third_uncommon] = three_least_common.as_slice() else {
        return Err(Invalid(format!(
            "Expected 3 or more distinct input values, found {}",
            frequencies.len()
        )));
    };

    let first_uncommon = first_uncommon.value as u64;
    let second_uncommon = second_uncommon.value as u64;
    let third_uncommon = third_uncommon.value as u64;

    println!(
        "Three most uncommon ids are {}, {}, and {}.  Mulitplied together, equals {}",
        first_uncommon,
        second_uncommon,
        third_uncommon,
        first_uncommon * second_uncommon * third_uncommon
    );

    Ok(())
}
