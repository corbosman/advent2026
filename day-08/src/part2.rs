use nom::bytes::complete::tag;
use nom::character::complete::{
    alpha1, line_ending, usize as nom_usize,
};
use nom::sequence::{delimited, preceded};
use nom::{IResult, Parser};

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, (seed, start, length)) = parse(input).unwrap();
    let seed: Vec<char> = seed.chars().collect();
    let start = start + 100_000_000_000_000;

    Ok((start..start + length).map(|position| walk_back(&seed, position)).collect())
}

// we walk backwards in time to find the character it was derived from in the seed
// it took a lot of debugging to figure this out.
fn walk_back(seed: &Vec<char>, mut position: usize) -> char {
    while position > seed.len() {
        let mut offset = position - seed.len();
        let mut n = 1;
        while offset > n {
            offset -= n;
            n += 1;
        }
        position = 2 * n - offset;
    }
    seed[position - 1]
}

fn parse(input: &str) -> IResult<&str, (&str, usize, usize)> {
    (
        delimited(tag("Seed: "), alpha1, line_ending),
        delimited(tag("Password start: "), nom_usize, line_ending),
        preceded(tag("Password length: "), nom_usize),
    ).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "Seed: abcde
Password start: 60
Password length: 8
";
        assert_eq!("edebcaac", process(input)?);
        Ok(())
    }
}
