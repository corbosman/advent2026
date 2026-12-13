use std::collections::{HashSet, VecDeque};

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{digit1, space1};
use nom::combinator::{map, value};
use nom::multi::separated_list1;
use nom::sequence::{delimited, separated_pair};
use nom::{IResult, Parser};

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    // read the input
    let (_, ops) = operations(input.trim()).unwrap();

    // deduplicate the states
    let mut seen = HashSet::from([Acc(0)]);

    // bfs queue
    let mut queue = VecDeque::from([Acc(0)]);

    // bfs
    while let Some(acc) = queue.pop_front() {
        for op in &ops {
            let calculated = acc.apply(op);
            if calculated.value_as_str().len() > 4 {
                continue;
            }
            if seen.contains(&calculated) {
                continue;
            }
            seen.insert(calculated);
            queue.push_back(calculated);
        }
    }

    let sum = seen.iter().map(|acc| acc.value()).sum::<u64>();
    Ok(sum.to_string())
}

#[derive(Debug, Clone)]
enum Op {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Acc(u64);

impl Acc {
    fn value(&self) -> u64 {
        self.0
    }

    fn value_as_str(&self) -> String {
        self.value().to_string()
    }

    fn apply(self, op: &Op) -> Self {
        let value = self.value();
        Acc(match op {
            Op::Append(n) => {
                let width = if *n == 0 {
                    1
                } else {
                    n.ilog10() + 1
                };
                value * 10u64.pow(width) + n
            }
            Op::Mul(n) => value * n,
            Op::Div(n) => value / n,
            Op::Replace { from, to } => self
                .value_as_str()
                .replace(from, to)
                .parse()
                .unwrap_or(0),
            Op::Oct => format!("{value:o}").parse().unwrap(),
            Op::Bksp => value / 10,
        })
    }
}

fn number(input: &str) -> IResult<&str, u64> {
    map(digit1, |d: &str| d.parse().unwrap()).parse(input)
}

fn operation(input: &str) -> IResult<&str, Op> {
    alt((
        value(Op::Bksp, tag("[bksp]")),
        value(Op::Oct, tag("[oct]")),
        map(delimited(tag("[*"), number, tag("]")),Op::Mul),
        map(delimited(tag("[/"), number, tag("]")),Op::Div),
        map(
            delimited(tag("["), separated_pair(digit1, tag("->"), digit1), tag("]")),
            |(from, to): (&str, &str)| Op::Replace { from: from.to_string(), to: to.to_string() },
        ),
        map(delimited(tag("["), number, tag("]")),Op::Append),
    ))
    .parse(input)
}

fn operations(input: &str) -> IResult<&str, Vec<Op>> {
    separated_list1(space1, operation).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("35332647", process(input)?);
        Ok(())
    }
}
