pub fn encode(input: &str) -> String {
    urlencoding::encode(input).to_string()
}

pub fn decode(input: &str) -> Result<String, String> {
    match urlencoding::decode(input) {
        Ok(decoded) => Ok(decoded.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_encode() {
        assert_eq!(encode("Hello World!"), "Hello%20World%21");
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(decode("Hello%20World%21").unwrap(), "Hello World!");
    }
}
