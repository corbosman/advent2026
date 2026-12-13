use std::collections::{HashMap, HashSet};

use nom::character::complete::{char, digit1, line_ending};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use nom::{IResult, Parser};
use pathfinding::matrix::Matrix;

// Known lights. The corner at (0,0) is whichever orientation puts all three here.
const KNOWN: [(u32, i32, i32); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, graph) = graph(input).unwrap();
    let grid = layout(&graph);
    let (x, y) = align_coordinates(grid, 2026);
    Ok(format!("{x},{y}"))
}

fn layout(graph: &HashMap<u32, HashSet<u32>>) -> Vec<Vec<u32>> {
    // find a corner
    let corner = graph.iter().filter(|(_, n)| n.len() == 2).map(|(&id, _)| id).min().unwrap();

    // get the 2 neighbors
    let mut pair = graph[&corner].iter().copied();

    // pick one as being the row
    let across = pair.next().unwrap();

    // pick the other as being the column
    let down = pair.next().unwrap();

    // initialize the grid with the row
    let mut grid = vec![walk_side(graph, corner, across)];

    // keep track of the left column
    let left_col = walk_side(graph, corner, down);

    let width = grid[0].len();

    // walk each row by starting with the left column, then check if the next cell has a neighbor above it, that's the row we want
    for r in 1..width {
        let above = grid.last().unwrap();
        let mut row = vec![left_col[r]];
        for x in 1..width {
            let left = row[x - 1];
            let up = above[x];
            let up_left = above[x - 1];
            let next = graph[&up].iter().copied().find(|&n| n != up_left && graph[&left].contains(&n)).unwrap();
            row.push(next);
        }
        grid.push(row);
    }
    grid
}

fn align_coordinates(grid: Vec<Vec<u32>>, target: u32) -> (i32, i32) {
    // use the matrix crate to make rotating and flipping easier
    let mut matrix = Matrix::from_rows(grid).unwrap();

    // try both orientations
    for _ in 0..=1 {
        // try all 4 rotations
        for _ in 0..=3 {
            let (x0, y0) = locate(&matrix, KNOWN[0].0);
            let shift_x = KNOWN[0].1 - x0;
            let shift_y = KNOWN[0].2 - y0;
            let matches = KNOWN.iter().all(|&(id, kx, ky)| {
                let (x, y) = locate(&matrix, id);
                x + shift_x == kx && y + shift_y == ky
            });
            if matches {
                let (tx, ty) = locate(&matrix, target);
                return (tx + shift_x, ty + shift_y);
            }
            matrix = matrix.rotated_cw(1);
        }
        matrix.flip_lr();
    }
    unreachable!("no orientation matched KNOWN lights")
}

fn locate(matrix: &Matrix<u32>, id: u32) -> (i32, i32) {
    matrix.items().find_map(|((r, c), &v)| (v == id).then_some((c as i32, r as i32))).unwrap()
}

// walk 1 side of the grid
fn walk_side(graph: &HashMap<u32, HashSet<u32>>, start: u32, first: u32) -> Vec<u32> {
    let mut row = vec![start, first];
    let mut prev = start;
    let mut cur = first;
    while graph[&cur].len() != 2 {
        let next = graph[&cur]
            .iter()
            .copied()
            .find(|&n| n != prev && graph[&n].len() < 4)
            .unwrap();
        prev = cur;
        cur = next;
        row.push(cur);
    }
    row
}


// read input using nom
fn graph(input: &str) -> IResult<&str, HashMap<u32, HashSet<u32>>> {
    let (input, lines) = separated_list1(line_ending, edge).parse(input.trim_end())?;
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    for (from, tos) in lines {
        for to in tos {
            graph.entry(from).or_default().insert(to);
            graph.entry(to).or_default().insert(from);
        }
    }
    Ok((input, graph))
}

fn edge(input: &str) -> IResult<&str, (u32, Vec<u32>)> {
    separated_pair(
        node,
        char('-'),
        separated_list1(char(','), node),
    )
    .parse(input)
}

fn node(input: &str) -> IResult<&str, u32> {
    map(digit1, |d: &str| d.parse().unwrap()).parse(input)
}
