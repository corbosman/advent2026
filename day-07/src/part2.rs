use std::collections::{HashMap, VecDeque};

use itertools::Itertools;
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

type Point = (i64, i64);
type Points = HashMap<String, Point>;

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, mut queue) = parse(input).unwrap();
    let mut found = Points::new();

    loop {
        queue = run(queue, &mut found);

        if let Some((x, y)) = found.get("X") {
            return Ok(format!("{x},{y}"));
        }

        let derived = parallelograms(&queue, &found);
        assert!(!derived.is_empty(), "stuck without X");
        queue.extend(derived);
    }
}

fn run(mut queue: VecDeque<Clue>, found: &mut Points) -> VecDeque<Clue> {
    let mut stalled = 0;
    while let Some(clue) = queue.pop_front() {
        match resolve(&clue, found) {
            Some((name, point)) => {
                found.entry(name).or_insert(point);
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
    queue
}

fn resolve(clue: &Clue, found: &Points) -> Option<(String, Point)> {
    let at = |name: &String| found.get(name).copied();
    match clue {
        Clue::Position { name, x, y } => Some((name.clone(), (*x, *y))),
        Clue::Delta { name, dx, dy, from } => match (at(name), at(from)) {
            (_, Some((x, y))) => Some((name.clone(), (x + dx, y + dy))),
            (Some((x, y)), None) => Some((from.clone(), (x - dx, y - dy))),
            (None, None) => None,
        },
        Clue::Between { name, a, b } => match (at(name), at(a), at(b)) {
            (_, Some((ax, ay)), Some((bx, by))) => Some((name.clone(), ((ax + bx) / 2, (ay + by) / 2))),
            (Some((nx, ny)), Some((ax, ay)), None) => Some((b.clone(), (2 * nx - ax, 2 * ny - ay))),
            (Some((nx, ny)), None, Some((bx, by))) => Some((a.clone(), (2 * nx - bx, 2 * ny - by))),
            _ => None,
        },
    }
}

// i saw this as a hint after getting stuck. It immediately clicked. I had a very similar idea but couldn't
// get it quite right. It also kind of reminded me of day-03, where we had to find squares.
// The idea is, 2 DELTA hints combined with 2 BETWEEN hints give another hint. See hint.png.
// The additional hints allow you to finish the unknowns.
fn parallelograms(stuck: &VecDeque<Clue>, found: &Points) -> Vec<Clue> {
    let mut steps: HashMap<(&str, &str), Point> = HashMap::new();
    let mut betweens = Vec::new();
    for clue in stuck {
        match clue {
            Clue::Delta { name, dx, dy, from } => {
                steps.insert((from, name), (*dx, *dy));
                steps.insert((name, from), (-dx, -dy));
            }
            Clue::Between { name, a, b } => betweens.push((name.as_str(), a.as_str(), b.as_str())),
            Clue::Position { .. } => {}
        }
    }

    // the step from p to q, if we know it
    let step = |p: &str, q: &str| -> Option<Point> {
        if p == q {
            return Some((0, 0));
        }
        if let Some(&step) = steps.get(&(p, q)) {
            return Some(step);
        }
        let ((px, py), (qx, qy)) = (found.get(p)?, found.get(q)?);
        Some((qx - px, qy - py))
    };
    let delta = |name: &str, (dx, dy): Point, from: &str| Clue::Delta { name: name.to_string(), dx, dy, from: from.to_string() };

    let mut derived = Vec::new();
    for [&(m1, a, c), &(m2, b, d)] in betweens.iter().array_combinations() {
        for (b, d) in [(b, d), (d, b)] {
            match (step(a, b), step(c, d), step(m1, m2)) {
                (Some(ab), Some(cd), None) if ab == cd => derived.push(delta(m2, ab, m1)),
                (Some(ab), None, Some(mm)) if ab == mm => derived.push(delta(d, ab, c)),
                (None, Some(cd), Some(mm)) if cd == mm => derived.push(delta(b, cd, a)),
                _ => {}
            }
        }
    }
    derived
}

// parse using nom
fn parse(input: &str) -> IResult<&str, VecDeque<Clue>> {
    map(separated_list1(line_ending, clue), VecDeque::from).parse(input.trim_end())
}

fn clue(input: &str) -> IResult<&str, Clue> {
    let (input, name) = word(input)?;
    let (input, _) = tag(" is ").parse(input)?;
    alt((
        map((tag("at "), coords), |(_, (x, y))| Clue::Position { name: name.clone(), x, y }),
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
            parse(include_str!("../input2.txt")).unwrap();
        assert!(rest.is_empty());
        assert_eq!(clues.len(), 801);
    }
}
