use biome_plugin_sdk::js_kinds;

biome_plugin_sdk::generate_plugin!();

mod conventions;
mod glob_match;
mod json_parse;
mod rules;

struct WirexPlugin;

impl Guest for WirexPlugin {
    fn target_language() -> String {
        "javascript".into()
    }

    fn rule_names() -> Vec<String> {
        vec![
            "fileNamingConvention".into(),
            "folderNamingConvention".into(),
        ]
    }

    fn query_kinds_for_rule(rule: String) -> Vec<u32> {
        match rule.as_str() {
            "fileNamingConvention" | "folderNamingConvention" => vec![js_kinds::JS_MODULE],
            _ => vec![],
        }
    }

    fn configure(rule: String, options_json: String) {
        match rule.as_str() {
            "fileNamingConvention" => rules::file_naming::configure(&options_json),
            "folderNamingConvention" => rules::folder_naming::configure(&options_json),
            _ => {}
        }
    }

    fn rule_metadata(rule: String) -> RuleMetadata {
        match rule.as_str() {
            "fileNamingConvention" => RuleMetadata {
                version: "0.1.0".into(),
                sources: vec!["eslint-plugin-check-file/filename-naming-convention".into()],
                recommended: true,
                fix_kind: None,
                category: Some("lint".into()),
                domains: vec![],
                deprecated: None,
                severity: Some("warning".into()),
                issue_number: None,
            },
            "folderNamingConvention" => RuleMetadata {
                version: "0.1.0".into(),
                sources: vec!["eslint-plugin-check-file/folder-naming-convention".into()],
                recommended: true,
                fix_kind: None,
                category: Some("lint".into()),
                domains: vec![],
                deprecated: None,
                severity: Some("warning".into()),
                issue_number: None,
            },
            _ => RuleMetadata {
                version: "0.0.0".into(),
                sources: vec![],
                recommended: false,
                fix_kind: None,
                category: None,
                domains: vec![],
                deprecated: None,
                severity: None,
                issue_number: None,
            },
        }
    }

    fn check(node: u32, rule: String) -> Vec<CheckResult> {
        match rule.as_str() {
            "fileNamingConvention" => rules::file_naming::check(node),
            "folderNamingConvention" => rules::folder_naming::check(node),
            _ => vec![],
        }
    }
}

export!(WirexPlugin);
