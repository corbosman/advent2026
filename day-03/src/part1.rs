use std::collections::{HashMap, HashSet};

use glam::IVec2;
use itertools::Itertools;
use nom::character::complete::{line_ending, none_of};
use nom::multi::{many0, separated_list1};
use nom::{IResult, Parser};
use nom_locate::{LocatedSpan, position};

type Span<'a> = LocatedSpan<&'a str>;

pub fn get_trees(input: Span) -> IResult<Span, (HashSet<IVec2>, i32, i32)> {
    let height: i32 = input.lines().count() as i32;
    let width: i32 = input.lines().map(|line| line.len() as i32).max().unwrap_or(0);
    let (input, rows) = separated_list1(line_ending, many0(cell)).parse(input)?;
    let trees = rows.iter().flatten().flatten().copied().collect::<HashSet<IVec2>>();
    Ok((input, (trees, width - 1, height - 1)))
}

fn cell(input: Span) -> IResult<Span, Option<IVec2>> {
    let (input, pos) = position(input)?;
    let x = pos.get_column() as i32 - 1;
    let y = pos.location_line() as i32 - 1;
    let (input, c) = none_of("\r\n").parse(input)?;
    match c {
        '#' => Ok((input, Some(IVec2::new(x, y)))),
        __ => Ok((input, None)),
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let mut count = 0;
    let (_, (map, _, _)) = get_trees(Span::new(input)).unwrap();

    let mut by_row: HashMap<i32, Vec<i32>> = HashMap::new();
    for tree in &map {
        by_row.entry(tree.y).or_default().push(tree.x);
    }

    for (&y, xs) in &by_row {
        for [x1, x2] in xs.iter().copied().array_combinations() {
            let side = (x1 - x2).abs();
            let x = x1.min(x2);
            if map.contains(&IVec2::new(x, y + side))
                && map.contains(&IVec2::new(x + side, y + side))
            {
                count += 1;
            }
        }
    }

    Ok(count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "#...#
.....
.....
.....
#...#
";
        assert_eq!("1", process(input)?);

        let input2 = ".#..#
.....
.....
.#..#
.....
";
        assert_eq!("1", process(input2)?);

        let input3 = ".....
.....
.##..
.##..
.....
";
        assert_eq!("1", process(input3)?);

        let input4 = "#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!("1", process(input4)?);

        let input5 = "#..#
.##.
.##.
#..#
";
        assert_eq!("2", process(input5)?);

        let input6 = "#...#
.....
..#.#
.....
#.#.#
";
        assert_eq!("2", process(input6)?);

        let input7 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        assert_eq!("2", process(input7)?);

        let input8 = ".##..
.##.#
.....
#.##.
..##.
";
        assert_eq!("2", process(input8)?);

        let input9 = "#.#.#
.....
#.#.#
.....
#.#.#
";
        assert_eq!("5", process(input9)?);

        let input10 = "#####
#####
#####
#####
#####
";
        assert_eq!("30", process(input10)?);
        Ok(())
    }
}
