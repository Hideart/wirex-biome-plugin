use std::sync::OnceLock;

use crate::biome::plugin::host;
use crate::biome::plugin::types::{CheckResult, Severity};
use crate::conventions;
use crate::glob_match;
use crate::json_parse;

/// Compiled rule: (folder_path_regex, convention_regex).
struct FolderNamingConfig {
    rules: Vec<(String, String)>,
}

static CONFIG: OnceLock<FolderNamingConfig> = OnceLock::new();

fn get_config() -> &'static FolderNamingConfig {
    CONFIG.get().unwrap_or(&DEFAULT_CONFIG)
}

static DEFAULT_CONFIG: FolderNamingConfig = FolderNamingConfig {
    rules: Vec::new(),
};

/// Called once from `Guest::configure()` when rule is "folderNamingConvention".
pub fn configure(options_json: &str) {
    let raw_rules = json_parse::parse_string_map(options_json, "folderNamingConvention");

    let mut compiled_rules = Vec::with_capacity(raw_rules.len());
    for (glob_pattern, convention_name) in &raw_rules {
        let path_regex = glob_match::folder_glob_to_regex(glob_pattern);
        if let Some(naming_regex) = conventions::convention_to_regex(convention_name) {
            compiled_rules.push((path_regex, naming_regex.to_string()));
        }
    }

    let _ = CONFIG.set(FolderNamingConfig {
        rules: compiled_rules,
    });
}

/// Called from `Guest::check()` when rule is "folderNamingConvention".
///
/// Extracts each folder segment from the file path and checks it against
/// matching glob rules. Reports one diagnostic per violating folder.
pub fn check(node: u32) -> Vec<CheckResult> {
    let config = get_config();
    if config.rules.is_empty() {
        return vec![];
    }

    let file_path = host::file_path();
    if file_path.is_empty() {
        return vec![];
    }

    // Split the path into segments and check each folder (skip the filename).
    let segments: Vec<&str> = file_path.split('/').collect();
    if segments.len() < 2 {
        return vec![];
    }

    let mut results = Vec::new();

    // Check each folder segment (everything except the last, which is the filename).
    for (i, folder) in segments.iter().enumerate() {
        // Skip the filename (last segment), empty segments, and special folders.
        if i == segments.len() - 1
            || folder.is_empty()
            || folder.starts_with('.')
            || folder.starts_with('(')
        {
            continue;
        }

        // Build the path up to and including this folder.
        let folder_path: String = segments[..=i].join("/");

        for (path_regex, convention_regex) in &config.rules {
            // Check if this folder falls under the glob pattern.
            if !host::regex_matches(&folder_path, path_regex) {
                continue;
            }

            // Folder is under this glob — check the naming convention.
            if host::regex_matches(folder, convention_regex) {
                break; // Valid, move to next folder.
            }

            let (start, end) = host::node_range(node);

            results.push(CheckResult {
                start,
                end,
                message: format!(
                    "Folder `{}` does not match the required naming convention.",
                    folder
                ),
                sev: Severity::Warning,
                actions: vec![],
                labels: vec![],
                notes: vec![format!(
                    "Expected folder name `{}` to match pattern: {}",
                    folder, convention_regex
                )],
                warnings: vec![],
                unnecessary: None,
                deprecated: None,
                verbose: None,
            });

            break; // First matching glob wins for this folder.
        }
    }

    results
}
