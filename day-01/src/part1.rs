use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let by_count: Vec<(i32, usize)> = input
        .lines()
        .map(|line| line.parse().unwrap())
        .counts()
        .into_iter()
        .sorted_by_key(|&(id, count)| (count, id))
        .rev()
        .take(3)
        .collect();
    let total: i32 = by_count.iter().map(|(id, _)| id).product();
    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
