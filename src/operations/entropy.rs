use std::collections::HashMap;
use std::fs;

pub fn calculate(file: &str) -> Result<f64, std::io::Error> {
    let data = fs::read(file)?;

    if data.is_empty() {
        return Ok(0.0);
    }

    let mut frequencies = HashMap::new();

    for byte in &data {
        *frequencies.entry(*byte).or_insert(0usize) += 1;
    }

    let len = data.len() as f64;

    let entropy = frequencies
        .values()
        .map(|count| {
            let p = *count as f64 / len;
            -p * p.log2()
        })
        .sum();

    Ok(entropy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entropy() {
        let entropy = calculate("examples/sample.txt").unwrap();

        assert!(entropy > 0.0);
    }
}
