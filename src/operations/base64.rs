use base64::{Engine as _, engine::general_purpose};

pub fn encode(input: &str) -> String {
    general_purpose::STANDARD.encode(input)
}

pub fn decode(input: &str) -> Result<String, base64::DecodeError> {
    let bytes = general_purpose::STANDARD.decode(input)?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_encode() {
        assert_eq!(encode("hello"), "aGVsbG8=");
    }

    #[test]
    fn test_base64_decode() {
        assert_eq!(decode("aGVsbG8=").unwrap(), "hello");
    }
}
