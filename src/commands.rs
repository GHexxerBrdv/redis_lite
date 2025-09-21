#[derive(Debug)]
pub enum Commands {
    Set(String, String),
    Get(String),
    Del(String),
    Unknown,
}

impl Commands {
    pub fn parse(input: &str) -> Self {
        let parts: Vec<&str> = input.trim().split_whitespace().collect();

        if parts.is_empty() {
            return Commands::Unknown;
        }

        match parts[0].to_uppercase().as_str() {
            "SET" if parts.len() == 3 => Commands::Set(parts[1].to_string(), parts[2].to_string()),
            "GET" if parts.len() == 2 => Commands::Get(parts[1].to_string()),
            "DEL" if parts.len() == 2 => Commands::Del(parts[1].to_string()),
            _ => Commands::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_state() {
        let cmd = Commands::parse("SET foo bar");
        match cmd {
            Commands::Set(k, v) => {
                assert_eq!(k, "foo");
                assert_eq!(v, "bar");
            }
            _ => panic!("Expected Set command"),
        }
    }
}
