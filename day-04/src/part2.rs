#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let row: String = input.lines().collect();
    Ok(find_repeated_string(&row).to_string())
}

// loop through increasing modulo until we find one that fits
fn find_repeated_string(row: &str) -> usize {
    let n = row.chars().count();
    (1..=n).find(|&p| fits(row, p)).unwrap_or(0)
}

fn fits(row: &str, p: usize) -> bool {
    let mut slot = vec!['?'; p];
    for (i, c) in row.chars().enumerate() {
        if c == '?' {
            continue;
        }
        let r = i % p;
        if slot[r] != '?' && slot[r] != c {
            return false;
        }
        slot[r] = c;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> crate::Result<()> {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}
