use regex::Regex;
use std::fs;

pub fn extract_ips(file: &str) -> Result<Vec<String>, std::io::Error> {
    let content = fs::read_to_string(file)?;

    let regex = Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap();

    let ips = regex
        .find_iter(&content)
        .map(|m| m.as_str().to_string())
        .collect();

    Ok(ips)
}

pub fn extract_urls(file: &str) -> Result<Vec<String>, std::io::Error> {
    let content = fs::read_to_string(file)?;

    let regex = Regex::new(r"https?://[^\s]+").unwrap();

    let urls = regex
        .find_iter(&content)
        .map(|m| m.as_str().to_string())
        .collect();

    Ok(urls)
}

pub fn extract_emails(file: &str) -> Result<Vec<String>, std::io::Error> {
    let content = fs::read_to_string(file)?;

    let regex = Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap();

    let emails = regex
        .find_iter(&content)
        .map(|m| m.as_str().to_string())
        .collect();

    Ok(emails)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_ips() {
        let ips = extract_ips("examples/sample.txt").unwrap();
        assert_eq!(ips.len(), 3);
    }

    #[test]
    fn test_extract_urls() {
        let urls = extract_urls("examples/sample.txt").unwrap();
        assert_eq!(urls.len(), 3);
    }

    #[test]
    fn test_extract_emails() {
        let emails = extract_emails("examples/sample.txt").unwrap();
        assert_eq!(emails.len(), 3);
    }
}
