use std::fs;

use serde_json::Value;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("enum propagation : started");

    // Path
    let path_ec = "./src/rust/error_codes.rs";
    let path_ej = "./src/error_codes.json";
    // String Concat
    let attr = "#[derive(Debug, Clone, Copy, enum_stringify::EnumStringify)]";
    let declaration = "pub enum ErrorCodes ";
    let variants = json_keys(path_ej)?;
    let open_brace = "{";
    let close_brace = "}";

    let content = format!("{attr}\n{declaration} {open_brace}\n\t{variants}\n{close_brace}");

    // file_write
    fs::write(path_ec, content)?;

    println!("enum propagation : finished");
    Ok(())
}

fn json_keys(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let json: Value = serde_json::from_str(&content)?;
    let keys: Vec<String> = json.as_object().unwrap().keys().cloned().collect();

    Ok(keys.join(",\n\t"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_keys() {
        let result = json_keys("./error_codes.json").unwrap();

        assert_eq!(result, "Sample");
    }

}
