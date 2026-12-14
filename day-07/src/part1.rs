use std::collections::{HashMap, VecDeque};

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{
    alpha1, char, i64 as nom_i64, line_ending,
};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use nom::{IResult, Parser};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Clue {
    Position { name: String, x: i64, y: i64 },
    Delta { name: String, dx: i64, dy: i64, from: String },
    Between { name: String, a: String, b: String },
}

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, clues) = parse(input).unwrap();
    let found = solve(clues);
    let (x, y) = lookup(&found, "SHOVEL").unwrap();
    Ok(format!("{x},{y}"))
}

// pop each clue. if its inputs are already located, store it.
// otherwise push it back. stop when a full pass makes no progress.
fn solve(mut queue: VecDeque<Clue>) -> HashMap<String, (i64, i64)> {
    let mut found = HashMap::new();
    let mut stalled = 0;
    while let Some(clue) = queue.pop_front() {
        match resolve(&clue, &found) {
            Some((x, y)) => {
                found.insert(name_of(&clue).to_string(), (x, y));
                stalled = 0;
            }
            None => {
                queue.push_back(clue);
                stalled += 1;
                if stalled >= queue.len() {
                    break;
                }
            }
        }
    }
    found
}

fn resolve(clue: &Clue, found: &HashMap<String, (i64, i64)>) -> Option<(i64, i64)> {
    match clue {
        Clue::Position { x, y, .. } => Some((*x, *y)),
        Clue::Delta { dx, dy, from, .. } => {
            let (x, y) = lookup(found, from)?;
            Some((x + dx, y + dy))
        }
        Clue::Between { a, b, .. } => {
            let (ax, ay) = lookup(found, a)?;
            let (bx, by) = lookup(found, b)?;
            Some(((ax + bx) / 2, (ay + by) / 2))
        }
    }
}

fn lookup(found: &HashMap<String, (i64, i64)>, name: &str) -> Option<(i64, i64)> {
    found.get(name).copied()
}

fn name_of(clue: &Clue) -> &str {
    match clue {
        Clue::Position { name, .. } | Clue::Delta { name, .. } | Clue::Between { name, .. } => name,
    }
}


// parse using nom
fn parse(input: &str) -> IResult<&str, VecDeque<Clue>> {
    map(separated_list1(line_ending, clue),VecDeque::from).parse(input.trim_end())
}

fn clue(input: &str) -> IResult<&str, Clue> {
    let (input, name) = word(input)?;
    let (input, _) = tag(" is ").parse(input)?;
    alt((
        map((tag("at "), coords), |(_, (x, y))| Clue::Position { name: name.clone(), x, y}),
        map((coords, tag(" from "), word), |((dx, dy), _, from)| Clue::Delta { name: name.clone(), dx, dy, from }),
        map((tag("between "), word, tag(" and "), word), |(_, a, _, b)| Clue::Between { name: name.clone(), a, b }),
    )).parse(input)
}

fn word(input: &str) -> IResult<&str, String> {
    map(alpha1, String::from).parse(input)
}

fn coords(input: &str) -> IResult<&str, (i64, i64)> {
    separated_pair(nom_i64, char(','), nom_i64).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let (rest, clues) =
            parse(include_str!("../input1.txt")).unwrap();
        assert!(rest.is_empty());
        assert_eq!(clues.len(), 801);
    }

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
        assert_eq!("10185,13797", process(input)?);
        Ok(())
    }
}
