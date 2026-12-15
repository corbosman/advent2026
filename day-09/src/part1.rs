use std::collections::HashMap;

use glam::IVec2;
use nom::character::complete::{line_ending, one_of};
use nom::multi::{many1, separated_list1};
use nom::{IResult, Parser};
use nom_locate::LocatedSpan;

type Span<'a> = LocatedSpan<&'a str>;

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, mut map) = parse(Span::new(input)).unwrap();

    // loop until we cant fit any more
    loop {
        let mut new_traces = Vec::new();

        // find all positions without a trace
        for (&position, _) in map.iter().filter(|(_, trace)| **trace == '.') {

            // check which trace fit there
            let fitting: Vec<char> = "|-F7LJ".chars().filter(|&trace| fits(&map, position, trace)).collect();

            // if only 1 fits, place it.
            if fitting.len() == 1 {
                new_traces.push((position, fitting[0]));
            }
        }

        if new_traces.is_empty() {
            break;
        }

        map.extend(new_traces);
    }

    let total: i64 = map
        .iter()
        .map(|(position, trace)| {
            let base = match trace {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            base * (1 + position.y + 1000 * position.x) as i64
        })
        .sum();

    Ok(total.to_string())
}

fn connections(trace: char) -> &'static [IVec2] {
    match trace {
        '|' => &[IVec2::NEG_Y, IVec2::Y],
        '-' => &[IVec2::NEG_X, IVec2::X],
        'F' => &[IVec2::Y, IVec2::X],
        '7' => &[IVec2::Y, IVec2::NEG_X],
        'L' => &[IVec2::NEG_Y, IVec2::X],
        'J' => &[IVec2::NEG_Y, IVec2::NEG_X],
        _ => &[],
    }
}

fn fits(map: &HashMap<IVec2, char>, position: IVec2, trace: char) -> bool {
    [IVec2::NEG_Y, IVec2::Y, IVec2::NEG_X, IVec2::X].iter().all(|&direction| {
        let trace_connects = connections(trace).contains(&direction);
        match map.get(&(position + direction)) {
            Some('.') => true,

            Some(&neighbour) => {
                let neighbour_connects = connections(neighbour).contains(&-direction);
                trace_connects == neighbour_connects
            }

            None => !trace_connects,
        }
    })
}


fn parse(input: Span) -> IResult<Span, HashMap<IVec2, char>> {
    let (input, rows) = separated_list1(line_ending, many1(trace)).parse(input)?;
    Ok((input, rows.into_iter().flatten().collect()))
}

fn trace(input: Span) -> IResult<Span, (IVec2, char)> {
    let x = input.get_column() as i32 - 1;
    let y = input.location_line() as i32 - 1;
    let (input, trace) = one_of("#.|-F7LJ").parse(input)?;
    Ok((input, (IVec2::new(x, y), trace)))
}


fn print_map(map: &HashMap<IVec2, char>) {
    let last = map.keys().fold(IVec2::ZERO, |last, &position| last.max(position));
    for y in 0..=last.y {
        for x in 0..=last.x {
            print!("{}", map[&IVec2::new(x, y)]);
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
      let input = "...#..
......
F...F.
L..7..
......
...#..
";
        assert_eq!("290521", process(input)?);

        let input2= "F-7
|#|
L-J
";
                assert_eq!("50104", process(input2)?);

        let input3= "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
                                assert_eq!("1853455", process(input3)?);
        Ok(())
    }
}
