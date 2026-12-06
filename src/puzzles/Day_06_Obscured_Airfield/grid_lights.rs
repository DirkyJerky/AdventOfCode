use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use nom::{
    Finish, IResult, Parser,
    character::complete::{char, u32 as parse_u32},
    combinator::{all_consuming, map},
    multi::separated_list0,
    sequence::separated_pair,
};

use crate::error::PuzzleError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridLightDefinition {
    from: u32,
    to: Vec<u32>,
}

impl FromStr for GridLightDefinition {
    type Err = PuzzleError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse(input: &str) -> IResult<&str, GridLightDefinition> {
            all_consuming(map(
                separated_pair(parse_u32, char('-'), separated_list0(char(','), parse_u32)),
                |(from, to)| GridLightDefinition { from, to },
            ))
            .parse(input)
        }

        parse(s)
            .finish()
            .map(|(_, def)| def)
            .map_err(|err| PuzzleError::InvalidInput(format!("Parse error: {}", err.to_string())))
    }
}

impl GridLightDefinition {
    pub fn from(&self) -> &u32 {
        &self.from
    }
    pub fn to(&self) -> &Vec<u32> {
        &self.to
    }
}

impl GridLightDefinition {}
pub struct GridLights {
    connection_map: HashMap<u32, HashSet<u32>>,
}

impl GridLights {
    pub fn new() -> Self {
        Self {
            connection_map: HashMap::new(),
        }
    }

    pub fn add(&mut self, definition: &GridLightDefinition) {
        let from = definition.from();

        for to in definition.to().iter() {
            self.connection_map
                .entry(*from)
                .or_insert_with(|| HashSet::new())
                .insert(*to);
            self.connection_map
                .entry(*to)
                .or_insert_with(|| HashSet::new())
                .insert(*from);
        }
    }

    pub fn corners(&self) -> Result<(u32, u32, u32, u32), PuzzleError> {
        let mut found_corners = Vec::with_capacity(4);

        for (k, v) in self.connection_map.iter() {
            match v.len() {
                2 => {
                    if found_corners.len() >= 4 {
                        return Err(PuzzleError::UnexpectedSituation(format!(
                            "Found a fifth corner! Value: {}",
                            *k
                        )));
                    }

                    found_corners.push(*k)
                }
                3 | 4 => {}
                _ => {
                    return Err(PuzzleError::UnexpectedSituation(format!(
                        "Found a node with an invalid connection count!  Connections: {}",
                        v.len()
                    )));
                }
            }
        }

        let [c1, c2, c3, c4] = found_corners.as_slice() else {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "Found an invalid number of corners!  Expected 4, found: {}",
                found_corners.len()
            )));
        };

        Ok((*c1, *c2, *c3, *c4))
    }

    pub fn find_center(&self) -> Result<u32, PuzzleError> {
        let corners = self.corners()?;

        let mut traversed_set: HashSet<u32> = HashSet::new();
        let mut iter_set: HashSet<u32> = HashSet::new();
        iter_set.extend([corners.0, corners.1, corners.2, corners.3]);
        let mut next_set: HashSet<u32> = HashSet::new();

        while iter_set.len() > 0 {
            if iter_set.len() == 1 {
                for val in iter_set.iter() {
                    return Ok(*val);
                }
            }

            for to_iter in iter_set.iter() {
                let Some(next) = self.connection_map.get(to_iter) else {
                    return Err(PuzzleError::UnexpectedSituation(format!(
                        "Dangling reference! ID: {}",
                        to_iter
                    )));
                };

                next_set.extend(next);
            }

            traversed_set.extend(iter_set);
            iter_set = next_set.difference(&traversed_set).copied().collect();
            next_set = HashSet::new();
        }

        Err(PuzzleError::UnexpectedSituation(format!(
            "Could not find the middle!"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good() {
        let connections: [&'static str; _] =
            ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

        let mut grid_lights = GridLights::new();

        for connection in connections {
            grid_lights.add(&GridLightDefinition::from_str(connection).unwrap());
        }

        assert_eq!(grid_lights.find_center().unwrap(), 6)
    }
}
