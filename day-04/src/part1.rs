#[tracing::instrument]
pub fn process(input: &str) -> crate::Result<String> {
    let total: usize = input.lines().map(find_modulo).sum();
    Ok(total.to_string())
}

// loop through increasing modulo until we find one that fits
fn find_modulo(row: &str) -> usize {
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
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}
