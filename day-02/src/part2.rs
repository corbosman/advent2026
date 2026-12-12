// find the next longest distance
fn longest_distance(current: usize, counts: &[usize; 6]) -> (usize, u8) {
    (1..6)
        .map(|step| ((current + 6 - step) % 6, (6 - step) as u8))
        .find(|&(idx, _)| counts[idx] > 0)
        .expect("no colors left")
}

#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let mut total = 0;
    let mut current = 0;

    // create an array of counts for each color, using the idea of day 01.
    let mut counts = [0; 6];
    for color in input.trim().chars() {
        let idx = "roygbv".find(color).unwrap();
        counts[idx] += 1;
    }

    // total number of colors
    let mut remaining: usize = counts.iter().sum();

    // loop until we have no colors left
    while remaining > 0 {
        let here = counts[current];

        // slight optimization, we can simply loop the same colors for how many of them are left. X*6
        if here > 0 {
            total += (here * 6) as i32;
            remaining -= here;
            counts[current] = 0;
            if remaining == 0 {
                break;
            }
        }

        // find the next longest distance
        let (next, dist) = longest_distance(current, &counts);
        total += dist as i32;
        counts[next] -= 1;
        current = next;
        remaining -= 1;
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "rybryb";
        assert_eq!("32", process(input)?);

        let input2 = "vrvbvg";
        assert_eq!("33", process(input2)?);

        let input3 = "groovyyoyo";
        assert_eq!("55", process(input3)?);

        let input4 = "roygbvroygbvroygbv";
        assert_eq!("103", process(input4)?);
        Ok(())
    }
}
