use std::fs;

pub struct TextStats {
    pub characters: usize,
    pub words: usize,
    pub lines: usize,
}

pub fn analyze(file: &str) -> Result<TextStats, std::io::Error> {
    let content = fs::read_to_string(file)?;

    Ok(TextStats {
        characters: content.chars().count(),
        words: content.split_whitespace().count(),
        lines: content.lines().count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats() {
        let stats = analyze("examples/sample.txt").unwrap();

        assert!(stats.characters > 0);
        assert!(stats.words > 0);
        assert!(stats.lines > 0);
    }
}
