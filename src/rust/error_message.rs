use crate::error_codes::ErrorCodes;

pub fn error_message(error_code: ErrorCodes) -> String {
    let content = std::fs::read_to_string("./src/error_codes.json").unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();

    json[&error_code.to_string()]
        .as_str()
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_message() {
        let message = error_message(ErrorCodes::Sample);

        assert_eq!(message, "ERROR MESSAGE");
    }
}
