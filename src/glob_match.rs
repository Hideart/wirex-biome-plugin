/// Converts a file glob pattern to a regex string for matching against file paths.
///
/// Supports common patterns:
/// - `**/*.ts`           -> `\.ts$`
/// - `**/*.{ts,tsx}`     -> `\.(ts|tsx)$`
/// - `**/*.{ts,js,mjs}`  -> `\.(ts|js|mjs)$`
pub fn glob_to_regex(glob: &str) -> String {
    // Strip leading `**/` — we match against the full path with `$` anchor.
    let pattern = glob.strip_prefix("**/").unwrap_or(glob);

    // Handle `*.{ext1,ext2,...}` form.
    if let Some(rest) = pattern.strip_prefix("*.") {
        if let Some(inner) = rest.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            let alts: Vec<&str> = inner.split(',').collect();
            let escaped: Vec<String> = alts.iter().map(|e| regex_escape(e)).collect();
            return format!(r"\.({})$", escaped.join("|"));
        }
        // Simple single extension: `*.ts`.
        return format!(r"\.{}$", regex_escape(rest));
    }

    // Fallback: escape the whole pattern and anchor at end.
    format!("{}$", regex_escape(pattern))
}

/// Converts a folder glob pattern to a regex for matching folder paths.
///
/// Supports:
/// - `src/**`             -> matches any path containing `/src/` or ending with `/src`
/// - `**/components/**`   -> matches any path containing `/components/`
/// - `src/components/**`  -> matches any path containing `/src/components/`
pub fn folder_glob_to_regex(glob: &str) -> String {
    // Strip trailing `/**` or `/*` — we just want the path prefix.
    let pattern = glob
        .strip_suffix("/**")
        .or_else(|| glob.strip_suffix("/*"))
        .unwrap_or(glob);

    // Strip leading `**/`.
    let pattern = pattern.strip_prefix("**/").unwrap_or(pattern);

    if pattern.is_empty() {
        // `**` alone matches everything.
        return ".*".to_string();
    }

    // Build a regex that matches the pattern as a path segment boundary.
    // e.g. "src/components" -> "(^|/)src/components(/|$)"
    let escaped = regex_escape(pattern);
    format!("(^|/){escaped}(/|$)")
}

/// Escapes regex meta-characters in a literal string.
fn regex_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '.' | '+' | '*' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '^' | '$'
            | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}
