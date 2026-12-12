use std::collections::HashSet;

use glam::IVec2;
use nom::character::complete::{line_ending, none_of};
use nom::multi::{many0, separated_list1};
use nom::{IResult, Parser};
use nom_locate::{LocatedSpan, position};

type Span<'a> = LocatedSpan<&'a str>;

pub fn get_trees(
    input: Span,
) -> IResult<Span, (HashSet<IVec2>, i32, i32)> {
    let height: i32 = input.lines().count() as i32;
    let width: i32 = input
        .lines()
        .map(|line| line.len() as i32)
        .max()
        .unwrap_or(0);
    let (input, rows) =
        separated_list1(line_ending, many0(cell))
            .parse(input)?;
    let trees = rows
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect::<HashSet<IVec2>>();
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
    let (_, (map, _, _)) =
        get_trees(Span::new(input)).unwrap();

    // get 2 trees, create an edge. Then check if the opposite edge exists.
    for &tree1 in &map {
        for &tree2 in &map {
            let edge = tree2 - tree1;

            // points are the same
            if edge == IVec2::ZERO {
                continue;
            }

            // get the other edge
            let rot = edge.perp();
            let tree3 = tree1 + rot;
            let tree4 = tree2 + rot;

            // do these exist, then we have a square
            if !map.contains(&tree3)
                || !map.contains(&tree4)
            {
                continue;
            }

            let top_left = [tree1, tree2, tree3, tree4]
                .into_iter()
                .min_by_key(|corner| (corner.y, corner.x))
                .unwrap();
            if top_left == tree1 {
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

        let input2 = ".#...
....#
.....
#....
...#.
";
        assert_eq!("1", process(input2)?);

        let input3 = "..#..
.....
#...#
.....
..#..
";
        assert_eq!("1", process(input3)?);

        let input4 = "....#..
.......
#......
.......
......#
.......
..#....
";
        assert_eq!("1", process(input4)?);

        let input5 = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
        assert_eq!("6", process(input5)?);

        let input6 = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
        assert_eq!("6", process(input6)?);

        let input7 = "#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!("5", process(input7)?);

        let input8 = "#######
#######
#######
#######
#######
#######
#######
";
        assert_eq!("196", process(input8)?);
        Ok(())
    }
}
