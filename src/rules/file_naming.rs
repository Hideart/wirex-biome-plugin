use std::sync::OnceLock;

use crate::biome::plugin::host;
use crate::biome::plugin::types::{CheckResult, Severity};
use crate::conventions;
use crate::glob_match;
use crate::json_parse;

/// Compiled rule: (path_regex, convention_regex).
struct FileNamingConfig {
    rules: Vec<(String, String)>,
    ignore_middle_extensions: bool,
}

static CONFIG: OnceLock<FileNamingConfig> = OnceLock::new();

fn get_config() -> &'static FileNamingConfig {
    CONFIG.get().unwrap_or(&DEFAULT_CONFIG)
}

static DEFAULT_CONFIG: FileNamingConfig = FileNamingConfig {
    rules: Vec::new(),
    ignore_middle_extensions: false,
};

/// Called once from `Guest::configure()` when rule is "fileNamingConvention".
pub fn configure(options_json: &str) {
    let raw_rules = json_parse::parse_string_map(options_json, "fileNamingConvention");

    let mut compiled_rules = Vec::with_capacity(raw_rules.len());
    for (glob_pattern, convention_name) in &raw_rules {
        let path_regex = glob_match::glob_to_regex(glob_pattern);
        if let Some(naming_regex) = conventions::convention_to_regex(convention_name) {
            compiled_rules.push((path_regex, naming_regex.to_string()));
        }
    }

    let ignore_middle_extensions =
        biome_plugin_sdk::options::get_bool(options_json, "ignoreMiddleExtensions")
            .unwrap_or(false);

    let _ = CONFIG.set(FileNamingConfig {
        rules: compiled_rules,
        ignore_middle_extensions,
    });
}

/// Check if a filename has middle extensions (e.g. "Button.styles.ts" has
/// middle extension "styles", while "Button.ts" does not).
fn has_middle_extensions(filename: &str) -> bool {
    // Count dots: "a.b.c" has 2 dots → 1 middle extension
    filename.chars().filter(|&c| c == '.').count() > 1
}

/// Called from `Guest::check()` when rule is "fileNamingConvention".
pub fn check(node: u32) -> Vec<CheckResult> {
    let config = get_config();
    if config.rules.is_empty() {
        return vec![];
    }

    let file_path = host::file_path();
    if file_path.is_empty() {
        return vec![];
    }

    // Extract filename (last path segment).
    let filename = match file_path.rsplit('/').next() {
        Some(name) if !name.is_empty() => name,
        _ => return vec![],
    };

    // Extract basename by stripping extensions.
    let basename = if config.ignore_middle_extensions {
        // Strip from first `.`: "Button.test.tsx" -> "Button"
        filename.split('.').next().unwrap_or(filename)
    } else {
        // Strip from last `.`: "Button.test.tsx" -> "Button.test"
        match filename.rsplit_once('.') {
            Some((base, _ext)) => base,
            None => filename,
        }
    };

    let has_middle_ext = config.ignore_middle_extensions && has_middle_extensions(filename);

    for (path_regex, convention_regex) in &config.rules {
        if !host::regex_matches(&file_path, path_regex) {
            continue;
        }

        // File matches this glob — check the naming convention.
        if host::regex_matches(basename, convention_regex) {
            return vec![];
        }

        // When ignoreMiddleExtensions is on and the file has middle
        // extensions (e.g. "Component.styles.ts"), also accept the basename
        // if it matches ANY other configured convention. This covers the
        // common pattern where PascalCase components have companion files
        // like Component.types.ts or Component.styles.ts.
        if has_middle_ext {
            let matches_any = config.rules.iter().any(|(_, other_regex)| {
                host::regex_matches(basename, other_regex)
            });
            if matches_any {
                return vec![];
            }
        }

        let (start, end) = host::node_range(node);

        return vec![CheckResult {
            start,
            end,
            message: format!(
                "Filename `{}` does not match the required naming convention.",
                filename
            ),
            sev: Severity::Warning,
            actions: vec![],
            labels: vec![],
            notes: vec![format!(
                "Expected basename `{}` to match pattern: {}",
                basename, convention_regex
            )],
            warnings: vec![],
            unnecessary: None,
            deprecated: None,
            verbose: None,
        }];
    }

    // No glob matched this file — no diagnostic.
    vec![]
}
