/// Maps a naming convention name to a regex pattern.
///
/// Shared by file naming and future folder naming rules.
pub fn convention_to_regex(name: &str) -> Option<&'static str> {
    match name {
        "CAMEL_CASE" => Some(r"^[a-z][a-zA-Z0-9]*$"),
        "PASCAL_CASE" => Some(r"^[A-Z][a-zA-Z0-9]*$"),
        "SNAKE_CASE" => Some(r"^[a-z][a-z0-9]*(_[a-z0-9]+)*$"),
        "KEBAB_CASE" => Some(r"^[a-z][a-z0-9]*(-[a-z0-9]+)*$"),
        "SCREAMING_SNAKE_CASE" => Some(r"^[A-Z][A-Z0-9]*(_[A-Z0-9]+)*$"),
        "FLAT_CASE" => Some(r"^[a-z][a-z0-9]*$"),
        _ => None,
    }
}
