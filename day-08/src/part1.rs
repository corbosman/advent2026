use nom::bytes::complete::tag;
use nom::character::complete::{
    alpha1, line_ending, usize as nom_usize,
};
use nom::sequence::{delimited, preceded};
use nom::{IResult, Parser};

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, (seed, start, length)) = parse(input).unwrap();
    let mut password: Vec<char> = seed.chars().collect();

    for n in 1.. {
        let taken: Vec<char> = password[n - 1..][..n].iter().rev().copied().collect();
        password.extend(taken);
        if password.len() > start + length {
            break;
        }
    }

    Ok(password[start - 1..][..length].iter().collect())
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
        assert_eq!("dceacbed", process(input)?);
        Ok(())
    }
}
