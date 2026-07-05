pub fn encode(input: &str) -> String {
    hex::encode(input)
}

pub fn decode(input: &str) -> Result<String, hex::FromHexError> {
    let bytes = hex::decode(input)?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_encode() {
        assert_eq!(encode("hello"), "68656c6c6f");
    }

    #[test]
    fn test_hex_decode() {
        assert_eq!(decode("68656c6c6f").unwrap(), "hello");
    }
}
