use std::process::{Command, Stdio};

use crate::core::config::Config;

pub fn run(config: &Config, command: &str, args: &[String]) {
    let Some((_name, engine)) = config.search_engines
        .iter()
        .find(|(name, engine)| {
            name.as_str() == command || engine.shortcut == command
        })
    else {
        println!("Unknown command: {}", command);
        return;
    };

    if args.is_empty() {
        println!("Query is missing.");
        return;
    }

    let query = args.join(" ");
    let url = engine.url.replace("{query}", &encode_query(&query));

    open_browser(config, &url);
}

// Encode the query as a URL component, leaving the engine template unchanged.
fn encode_query(query: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::with_capacity(query.len());

    for byte in query.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(char::from(byte));
            }
            _ => {
                encoded.push('%');
                encoded.push(char::from(HEX[(byte >> 4) as usize]));
                encoded.push(char::from(HEX[(byte & 0x0f) as usize]));
            }
        }
    }

    encoded
}

pub fn open_browser(config: &Config, url: &str) {
    Command::new(&config.browser)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("Failed to open browser");
}

#[cfg(test)]
mod tests {
    use super::encode_query;

    #[test]
    fn plain_query() {
        assert_eq!(encode_query("rust wgpu"), "rust%20wgpu");
        assert_eq!(encode_query("a-Z_0.~-9"), "a-Z_0.~-9");
    }

    #[test]
    fn reserved_characters() {
        assert_eq!(encode_query("C++ & Rust"), "C%2B%2B%20%26%20Rust");
        assert_eq!(encode_query("C# async"), "C%23%20async");
        assert_eq!(encode_query("Rust&sort=stars"), "Rust%26sort%3Dstars");
        assert_eq!(encode_query("100% /?="), "100%25%20%2F%3F%3D");
    }

    #[test]
    fn utf8_query() {
        assert_eq!(
            encode_query("привет"),
            "%D0%BF%D1%80%D0%B8%D0%B2%D0%B5%D1%82"
        );
        assert_eq!(encode_query("🦀"), "%F0%9F%A6%80");
    }
}
