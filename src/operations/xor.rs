pub fn xor(input: &str, key: &str) -> String {
    if key.is_empty() {
        return String::new();
    }

    let key_bytes = key.as_bytes();

    input
        .bytes()
        .enumerate()
        .map(|(i, b)| b ^ key_bytes[i % key_bytes.len()])
        .map(|b| format!("{:02x}", b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xor() {
        assert_eq!(xor("hello", "key"), "030015070a");
    }
}
