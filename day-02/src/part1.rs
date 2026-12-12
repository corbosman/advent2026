const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn distance(from: usize, to: usize) -> u8 {
    ((to + 5 - from) % 6 + 1) as u8
}

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let mut total = 0;
    let mut current = 0;

    for color in input.trim().chars() {
        let next = WAYPOINTS.iter().position(|&c| c == color).unwrap();
        total += distance(current, next) as i32;
        current = next;
    }
    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "obbvb";
        assert_eq!("16", process(input)?);

        let input2 = "roygbv";
        assert_eq!("11", process(input2)?);
        Ok(())
    }
}
