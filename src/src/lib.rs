use wasm_bindgen::prelude::*;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Serialize)]
pub struct DiffResult {
    pub missing_in_env: Vec<String>,
    pub extra_in_env: Vec<String>,
}

fn parse_env_keys(content: &str) -> HashSet<String> {
    let mut keys = HashSet::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(idx) = trimmed.find('=') {
            let key = trimmed[..idx].trim().to_string();
            if !key.is_empty() {
                keys.insert(key);
            }
        }
    }
    keys
}

#[wasm_bindgen]
pub fn diff_env(env_content: &str, example_content: &str) -> String {
    let env_keys = parse_env_keys(env_content);
    let example_keys = parse_env_keys(example_content);

    let mut missing_in_env: Vec<String> = example_keys
        .difference(&env_keys)
        .cloned()
        .collect();
    missing_in_env.sort();

    let mut extra_in_env: Vec<String> = env_keys
        .difference(&example_keys)
        .cloned()
        .collect();
    extra_in_env.sort();

    let result = DiffResult {
        missing_in_env,
        extra_in_env,
    };

    serde_json::to_string(&result).unwrap_or_else(|_| "{}".to_string())
}
