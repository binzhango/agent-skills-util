//! Configuration file parsing module
//!
//! Parses YAML and JSON configuration files for batch skill downloads.

use std::path::Path;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Configuration structure for batch skill downloads.
///
/// This structure represents a configuration file that lists multiple skills
/// to be downloaded. It can be serialized to/from YAML or JSON formats.
///
/// # Example
///
/// ```
/// use ai_skill_manager::{SkillConfig, SkillEntry};
///
/// let config = SkillConfig {
///     skills: vec![
///         SkillEntry {
///             repo: "https://github.com/example/skills".to_string(),
///             path: "skills/code-review".to_string(),
///             assistant: "copilot".to_string(),
///         },
///     ],
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct SkillConfig {
    pub skills: Vec<SkillEntry>,
}

/// Individual skill entry in a configuration file.
///
/// Each entry specifies a single skill to be downloaded, including the
/// repository URL, path within the repository, and target assistant.
///
/// # Fields
///
/// * `repo` - Git repository URL (required, non-empty)
/// * `path` - Path to the skill within the repository (required, non-empty)
/// * `assistant` - Target assistant name (required, non-empty)
///
/// # Example
///
/// ```
/// use ai_skill_manager::SkillEntry;
///
/// let entry = SkillEntry {
///     repo: "https://github.com/example/skills".to_string(),
///     path: "skills/code-review".to_string(),
///     assistant: "copilot".to_string(),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct SkillEntry {
    pub repo: String,
    pub path: String,
    pub assistant: String,
}

/// Parses a configuration file (YAML or JSON).
///
/// This function reads a configuration file and parses it based on the file
/// extension. It supports both YAML (.yaml, .yml) and JSON (.json) formats.
/// The function also validates that all required fields are present and non-empty.
///
/// # Arguments
///
/// * `file_path` - Path to the configuration file
///
/// # Supported Formats
///
/// - **YAML**: Files with `.yaml` or `.yml` extensions
/// - **JSON**: Files with `.json` extension
///
/// # Validation
///
/// The function validates that each skill entry has:
/// - A non-empty `repo` field
/// - A non-empty `path` field
/// - A non-empty `assistant` field
///
/// # Returns
///
/// Returns `Ok(SkillConfig)` if parsing and validation succeed, or an error
/// if the file cannot be read, parsed, or validated.
///
/// # Errors
///
/// Returns an error if:
/// - The file cannot be read
/// - The file extension is not supported (.yaml, .yml, or .json)
/// - The file contains invalid YAML or JSON syntax
/// - Any required field is missing or empty
///
/// # Example
///
/// ```no_run
/// use ai_skill_manager::parse_config;
/// use std::path::Path;
///
/// let config = parse_config(Path::new("skills.yaml")).unwrap();
/// println!("Found {} skills", config.skills.len());
/// ```
pub fn parse_config(file_path: &Path) -> Result<SkillConfig> {
    use anyhow::{Context, bail};
    use std::fs;
    
    // Read file contents
    let contents = fs::read_to_string(file_path)
        .context(format!("Failed to read config file: {:?}", file_path))?;
    
    // Detect format by extension
    let extension = file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    
    let config: SkillConfig = match extension {
        "yaml" | "yml" => {
            serde_yaml::from_str(&contents)
                .context("Failed to parse YAML config file")?
        }
        "json" => {
            serde_json::from_str(&contents)
                .context("Failed to parse JSON config file")?
        }
        _ => {
            bail!("Unsupported config file format. Use .yaml, .yml, or .json extension");
        }
    };
    
    // Validate required fields
    for (idx, skill) in config.skills.iter().enumerate() {
        if skill.repo.trim().is_empty() {
            bail!("Skill at index {} is missing required field 'repo'", idx);
        }
        if skill.path.trim().is_empty() {
            bail!("Skill at index {} is missing required field 'path'", idx);
        }
        if skill.assistant.trim().is_empty() {
            bail!("Skill at index {} is missing required field 'assistant'", idx);
        }
    }
    
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::fs;
    use tempfile::TempDir;

    // Property test for config round-trip
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        /// Feature: ai-skill-manager-rust, Property 4: Config Parsing Round-Trip
        /// **Validates: Requirements 3.1, 7.1, 7.2**
        ///
        /// For any valid SkillConfig structure, serializing it to YAML or JSON
        /// and then parsing it back should produce an equivalent structure.
        #[test]
        fn prop_config_roundtrip_yaml(
            repo in "https://github\\.com/[a-z]{3,10}/[a-z]{3,10}",
            path in "[a-z]{3,10}/[a-z]{3,10}",
            assistant in "copilot|claude|cursor|codeium|windsurf"
        ) {
            let config = SkillConfig {
                skills: vec![SkillEntry {
                    repo: repo.clone(),
                    path: path.clone(),
                    assistant: assistant.clone(),
                }]
            };
            
            // Create temp directory and file
            let temp_dir = TempDir::new().unwrap();
            let yaml_path = temp_dir.path().join("config.yaml");
            
            // Serialize to YAML
            let yaml = serde_yaml::to_string(&config).unwrap();
            fs::write(&yaml_path, yaml).unwrap();
            
            // Parse back
            let parsed = parse_config(&yaml_path).unwrap();
            
            // Should be equivalent
            assert_eq!(config.skills.len(), parsed.skills.len());
            assert_eq!(config.skills[0].repo, parsed.skills[0].repo);
            assert_eq!(config.skills[0].path, parsed.skills[0].path);
            assert_eq!(config.skills[0].assistant, parsed.skills[0].assistant);
        }
        
        #[test]
        fn prop_config_roundtrip_json(
            repo in "https://github\\.com/[a-z]{3,10}/[a-z]{3,10}",
            path in "[a-z]{3,10}/[a-z]{3,10}",
            assistant in "copilot|claude|cursor|codeium|windsurf"
        ) {
            let config = SkillConfig {
                skills: vec![SkillEntry {
                    repo: repo.clone(),
                    path: path.clone(),
                    assistant: assistant.clone(),
                }]
            };
            
            // Create temp directory and file
            let temp_dir = TempDir::new().unwrap();
            let json_path = temp_dir.path().join("config.json");
            
            // Serialize to JSON
            let json = serde_json::to_string(&config).unwrap();
            fs::write(&json_path, json).unwrap();
            
            // Parse back
            let parsed = parse_config(&json_path).unwrap();
            
            // Should be equivalent
            assert_eq!(config.skills.len(), parsed.skills.len());
            assert_eq!(config.skills[0].repo, parsed.skills[0].repo);
            assert_eq!(config.skills[0].path, parsed.skills[0].path);
            assert_eq!(config.skills[0].assistant, parsed.skills[0].assistant);
        }
        
        /// Feature: ai-skill-manager-rust, Property 5: Config Validation Rejects Invalid Input
        /// **Validates: Requirements 7.3, 7.4**
        ///
        /// For any config file missing required fields (repo, path, or assistant)
        /// or containing syntax errors, the parser should return an error.
        #[test]
        fn prop_config_validation_missing_repo(
            path in "[a-z]{3,10}/[a-z]{3,10}",
            assistant in "copilot|claude|cursor|codeium|windsurf"
        ) {
            // Create config with empty repo
            let temp_dir = TempDir::new().unwrap();
            let yaml_path = temp_dir.path().join("config.yaml");
            
            let yaml_content = format!(
                "skills:\n  - repo: \"\"\n    path: \"{}\"\n    assistant: \"{}\"",
                path, assistant
            );
            fs::write(&yaml_path, yaml_content).unwrap();
            
            // Should fail validation
            let result = parse_config(&yaml_path);
            assert!(result.is_err(), "Expected error for empty repo field");
            let err_msg = result.unwrap_err().to_string();
            assert!(err_msg.contains("repo"), "Error should mention 'repo' field");
        }
        
        #[test]
        fn prop_config_validation_missing_path(
            repo in "https://github\\.com/[a-z]{3,10}/[a-z]{3,10}",
            assistant in "copilot|claude|cursor|codeium|windsurf"
        ) {
            // Create config with empty path
            let temp_dir = TempDir::new().unwrap();
            let yaml_path = temp_dir.path().join("config.yaml");
            
            let yaml_content = format!(
                "skills:\n  - repo: \"{}\"\n    path: \"\"\n    assistant: \"{}\"",
                repo, assistant
            );
            fs::write(&yaml_path, yaml_content).unwrap();
            
            // Should fail validation
            let result = parse_config(&yaml_path);
            assert!(result.is_err(), "Expected error for empty path field");
            let err_msg = result.unwrap_err().to_string();
            assert!(err_msg.contains("path"), "Error should mention 'path' field");
        }
        
        #[test]
        fn prop_config_validation_missing_assistant(
            repo in "https://github\\.com/[a-z]{3,10}/[a-z]{3,10}",
            path in "[a-z]{3,10}/[a-z]{3,10}"
        ) {
            // Create config with empty assistant
            let temp_dir = TempDir::new().unwrap();
            let yaml_path = temp_dir.path().join("config.yaml");
            
            let yaml_content = format!(
                "skills:\n  - repo: \"{}\"\n    path: \"{}\"\n    assistant: \"\"",
                repo, path
            );
            fs::write(&yaml_path, yaml_content).unwrap();
            
            // Should fail validation
            let result = parse_config(&yaml_path);
            assert!(result.is_err(), "Expected error for empty assistant field");
            let err_msg = result.unwrap_err().to_string();
            assert!(err_msg.contains("assistant"), "Error should mention 'assistant' field");
        }
    }
    
    #[test]
    fn test_invalid_yaml_syntax() {
        let temp_dir = TempDir::new().unwrap();
        let yaml_path = temp_dir.path().join("config.yaml");
        
        // Write invalid YAML
        fs::write(&yaml_path, "skills:\n  - repo: invalid yaml {{{").unwrap();
        
        // Should fail parsing
        let result = parse_config(&yaml_path);
        assert!(result.is_err(), "Expected error for invalid YAML syntax");
    }
    
    #[test]
    fn test_invalid_json_syntax() {
        let temp_dir = TempDir::new().unwrap();
        let json_path = temp_dir.path().join("config.json");
        
        // Write invalid JSON
        fs::write(&json_path, "{\"skills\": [invalid json}").unwrap();
        
        // Should fail parsing
        let result = parse_config(&json_path);
        assert!(result.is_err(), "Expected error for invalid JSON syntax");
    }
    
    #[test]
    fn test_unsupported_extension() {
        let temp_dir = TempDir::new().unwrap();
        let txt_path = temp_dir.path().join("config.txt");
        
        // Write valid YAML but with wrong extension
        fs::write(&txt_path, "skills: []").unwrap();
        
        // Should fail due to unsupported extension
        let result = parse_config(&txt_path);
        assert!(result.is_err(), "Expected error for unsupported file extension");
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Unsupported"), "Error should mention unsupported format");
    }
}
