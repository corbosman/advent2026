use std::collections::{HashMap, HashSet};

use nom::character::complete::{char, digit1, line_ending};
use pathfinding::prelude::bfs;
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use nom::{IResult, Parser};

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let (_, graph) = graph(input).unwrap();
    Ok(find_center(&graph).to_string())
}

// we take advantage of the fact that we're told it's a grid.
// 1. find a corner node (2 neighbors)
// 2. walk along the side of the grid (3 neighbors) until we hit a corner again
// 3. now we know the width of the grid
// 4. walk along the diagonal for half of the width
fn find_center(graph: &HashMap<u32, HashSet<u32>>) -> u32 {
    let start = graph.iter().find(|(_, n)| n.len() == 2).map(|(&id, _)| id).unwrap();
    let width = side_width(graph, start);

    let mut visited = HashSet::new();
    let mut node = start;

    // walk along the diagonal for half of the width
    for _ in 0..width / 2 {
        let pair: Vec<u32> = graph[&node].iter().copied().filter(|n| !visited.contains(n)).collect();
        let next = next_diagonal(graph, node, &pair);

        visited.insert(node);
        visited.extend(pair);
        node = next;
    }
    node
}

// use the pathfinding bfs crate (we implented bfs manually already)
fn side_width(graph: &HashMap<u32, HashSet<u32>>, start: u32) -> u32 {
    let path = bfs(
        &start,
        |&node| {
            graph[&node].iter().copied().filter(|&next| {
                let deg = graph[&next].len();
                deg == 3 || (deg == 2 && next != start)
            })
        },
        |&node| node != start && graph[&node].len() == 2,
    )
    .unwrap();
    (path.len() - 1) as u32
}

// for each node in the pair, find which neighbor they have in common
fn next_diagonal(graph: &HashMap<u32, HashSet<u32>>, node: u32,pair: &[u32]) -> u32 {
    let mut common: Option<HashSet<u32>> = None;

    for &step in pair {
        let reach: HashSet<u32> = graph[&step].iter().copied().filter(|&next| next != node).collect();

        common = Some(match common {
            None => reach,
            Some(prev) => prev.intersection(&reach).copied().collect(),
        });
    }

    let mut hit = common.unwrap();
    let next = hit.iter().copied().next().unwrap();
    hit.remove(&next);

    assert!(hit.is_empty(), "diagonal step is not unique");
    next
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        assert_eq!("6", process(input)?);
        Ok(())
    }

    #[test]
    fn input_center() {
        let answer =
            process(include_str!("../input1.txt")).unwrap();
        assert_eq!(answer, "1360");
    }
}
