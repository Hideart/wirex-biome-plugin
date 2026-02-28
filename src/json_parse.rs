/// Extracts a JSON object value as a list of string key-value pairs.
///
/// Given JSON like `{"rules": {"**/*.ts": "CAMEL_CASE", "**/*.tsx": "PASCAL_CASE"}}`,
/// calling `parse_string_map(json, "rules")` returns:
/// `[("**/*.ts", "CAMEL_CASE"), ("**/*.tsx", "PASCAL_CASE")]`.
///
/// This is a lightweight parser for the specific shape we need, since the
/// plugin SDK's `options` module doesn't support map extraction.
pub fn parse_string_map(json: &str, key: &str) -> Vec<(String, String)> {
    let mut results = Vec::new();

    // Find `"key":` in the JSON.
    let needle = format!("\"{}\"", key);
    let Some(key_pos) = find_unquoted(json, &needle) else {
        return results;
    };

    // Skip past `"key"` and any whitespace/colon.
    let after_key = &json[key_pos + needle.len()..];
    let after_key = after_key.trim_start();
    let Some(after_colon) = after_key.strip_prefix(':') else {
        return results;
    };
    let after_colon = after_colon.trim_start();

    // Expect `{` for the nested object.
    let Some(body) = after_colon.strip_prefix('{') else {
        return results;
    };

    // Parse key-value pairs until we hit the matching `}`.
    let mut rest = body;
    loop {
        rest = rest.trim_start();

        if rest.starts_with('}') || rest.is_empty() {
            break;
        }

        // Skip comma between entries.
        if rest.starts_with(',') {
            rest = &rest[1..];
            rest = rest.trim_start();
        }

        // Parse key string.
        let Some((k, after_k)) = parse_json_string(rest) else {
            break;
        };
        rest = after_k.trim_start();

        // Expect colon.
        if rest.starts_with(':') {
            rest = &rest[1..];
            rest = rest.trim_start();
        } else {
            break;
        }

        // Parse value string.
        let Some((v, after_v)) = parse_json_string(rest) else {
            break;
        };
        rest = after_v;

        results.push((k, v));
    }

    results
}

/// Finds the byte position of `needle` in `json`, skipping over JSON strings.
fn find_unquoted(json: &str, needle: &str) -> Option<usize> {
    let bytes = json.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            // Skip over a JSON string.
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
        } else if json[i..].starts_with(needle) {
            return Some(i);
        } else {
            i += 1;
        }
    }
    None
}

/// Parses a JSON string starting at the current position.
/// Returns the unescaped string content and the remaining slice after the closing quote.
fn parse_json_string(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start();
    if !s.starts_with('"') {
        return None;
    }
    let rest = &s[1..];
    let mut result = String::new();
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'"' => result.push('"'),
                b'\\' => result.push('\\'),
                b'n' => result.push('\n'),
                b't' => result.push('\t'),
                b'r' => result.push('\r'),
                other => {
                    result.push('\\');
                    result.push(other as char);
                }
            }
            i += 2;
        } else if bytes[i] == b'"' {
            return Some((result, &rest[i + 1..]));
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }
    None
}
