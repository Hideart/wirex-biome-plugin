/// Maps a naming convention name to a regex pattern.
///
/// Accepts multiple formats: SCREAMING_SNAKE, camelCase, kebab-case.
/// E.g. "CAMEL_CASE", "camelCase", "camel-case" all map to the same regex.
pub fn convention_to_regex(name: &str) -> Option<&'static str> {
    match normalize(name).as_str() {
        "camelcase" => Some(r"^[a-z][a-zA-Z0-9]*$"),
        "pascalcase" => Some(r"^[A-Z][a-zA-Z0-9]*$"),
        "snakecase" => Some(r"^[a-z][a-z0-9]*(_[a-z0-9]+)*$"),
        "kebabcase" => Some(r"^[a-z][a-z0-9]*(-[a-z0-9]+)*$"),
        "screamingsnakecase" => Some(r"^[A-Z][A-Z0-9]*(_[A-Z0-9]+)*$"),
        "flatcase" => Some(r"^[a-z][a-z0-9]*$"),
        _ => None,
    }
}

/// Normalize convention name: lowercase and strip underscores/hyphens/spaces.
/// "CAMEL_CASE" -> "camelcase", "kebab-case" -> "kebabcase"
fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_' && *c != '-' && *c != ' ')
        .flat_map(|c| c.to_lowercase())
        .collect()
}
