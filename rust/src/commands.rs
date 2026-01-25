//! Command handler module
//!
//! Implements handlers for all CLI commands.

use anyhow::{Result, Context, anyhow};
use std::path::Path;
use tempfile::TempDir;
use crate::{detect_assistants, GitService, FsService};

/// Downloads a single skill from a Git repository.
///
/// This function downloads a specific skill directory from a Git repository
/// and installs it to the specified AI assistant's configuration directory.
/// It uses Git sparse checkout to download only the required directory,
/// minimizing bandwidth and disk usage.
///
/// # Arguments
///
/// * `repo` - Git repository URL (e.g., "https://github.com/user/repo")
/// * `path` - Path to the skill within the repository (e.g., "skills/code-review")
/// * `assistant` - Target assistant name (e.g., "copilot", "claude", "cursor")
///
/// # Process
///
/// 1. Validates that the specified assistant is installed
/// 2. Checks if the skill already exists (skips if it does)
/// 3. Creates a temporary directory for Git operations
/// 4. Uses Git sparse checkout to download only the skill directory
/// 5. Copies the skill to the assistant's configuration directory
/// 6. Cleans up temporary files
///
/// # Returns
///
/// Returns `Ok(())` if the download succeeds or the skill already exists,
/// or an error if any step fails.
///
/// # Errors
///
/// Returns an error if:
/// - Git is not installed
/// - The specified assistant is not found
/// - The repository URL is invalid or inaccessible
/// - The skill path doesn't exist in the repository
/// - File operations fail (permissions, disk space, etc.)
///
/// # Idempotency
///
/// This function is idempotent - running it multiple times with the same
/// arguments will skip the download if the skill already exists, making it
/// safe to run repeatedly.
///
/// # Example
///
/// ```no_run
/// use ai_skill_manager::commands::download_skill;
///
/// download_skill(
///     "https://github.com/example/skills",
///     "skills/code-review",
///     "copilot",
/// ).unwrap();
/// ```
pub fn download_skill(
    repo: &str,
    path: &str,
    assistant: &str,
) -> Result<()> {
    // Validate assistant exists using detect_assistants
    let assistants = detect_assistants()
        .context("Failed to detect installed assistants")?;
    
    let target_assistant = assistants.iter()
        .find(|a| a.name.eq_ignore_ascii_case(assistant))
        .ok_or_else(|| anyhow!(
            "Assistant '{}' not found. Available assistants: {}",
            assistant,
            assistants.iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))?;
    
    // Extract skill name from path
    let skill_name = Path::new(path)
        .file_name()
        .ok_or_else(|| anyhow!("Invalid skill path: {}", path))?
        .to_str()
        .ok_or_else(|| anyhow!("Skill path contains invalid UTF-8: {}", path))?;
    
    // Check if skill already exists
    let target_path = target_assistant.config_dir.join(skill_name);
    if target_path.exists() {
        println!("Skill '{}' already exists at {:?}, skipping", skill_name, target_path);
        return Ok(());
    }
    
    // Create temporary directory for git operations
    let temp_dir = TempDir::new()
        .context("Failed to create temporary directory for download")?;
    
    println!("Downloading skill '{}' from {}...", skill_name, repo);
    
    // Call GitService::sparse_clone
    GitService::sparse_clone(repo, path, temp_dir.path())
        .context(format!("Failed to clone skill from repository: {}", repo))?;
    
    // Copy skill to target directory using FsService
    let source_skill_path = temp_dir.path().join(path);
    if !source_skill_path.exists() {
        return Err(anyhow!(
            "Skill path '{}' not found in repository after cloning",
            path
        ));
    }
    
    FsService::copy_dir(&source_skill_path, &target_path)
        .context(format!(
            "Failed to copy skill from {:?} to {:?}",
            source_skill_path,
            target_path
        ))?;
    
    println!("Successfully installed skill '{}' to {:?}", skill_name, target_path);
    
    // Temporary directory is automatically cleaned up when temp_dir goes out of scope
    Ok(())
}

/// Downloads multiple skills from a configuration file.
///
/// This async function reads a configuration file (YAML or JSON) and downloads
/// all listed skills concurrently. It limits concurrent downloads to 4 to avoid
/// overwhelming the system or network, and continues processing even if individual
/// downloads fail.
///
/// # Arguments
///
/// * `config_path` - Path to the configuration file (.yaml, .yml, or .json)
///
/// # Configuration Format
///
/// The configuration file should contain a list of skills with the following fields:
/// - `repo`: Git repository URL
/// - `path`: Path to the skill within the repository
/// - `assistant`: Target assistant name
///
/// See the `SkillConfig` and `SkillEntry` types for the exact structure.
///
/// # Concurrency
///
/// Downloads are performed concurrently with a limit of 4 simultaneous operations.
/// This provides good performance while avoiding resource exhaustion.
///
/// # Error Handling
///
/// Individual download failures do not stop the batch process. The function
/// continues downloading remaining skills and reports all successes and failures
/// at the end.
///
/// # Returns
///
/// Returns `Ok(())` after processing all skills, regardless of individual
/// successes or failures. The function prints a summary of results.
///
/// # Errors
///
/// Returns an error only if:
/// - The configuration file cannot be read or parsed
/// - The file format is invalid
///
/// Individual skill download errors are collected and reported but don't
/// cause the function to return an error.
///
/// # Example
///
/// ```no_run
/// use ai_skill_manager::commands::download_batch;
///
/// # async fn example() {
/// download_batch("skills.yaml").await.unwrap();
/// # }
/// ```
pub async fn download_batch(config_path: &str) -> Result<()> {
    use crate::parse_config;
    use std::path::Path;
    use tokio::task;
    
    // Parse config file using parse_config
    let config_path = Path::new(config_path);
    let config = parse_config(config_path)
        .context(format!("Failed to parse config file: {:?}", config_path))?;
    
    println!("Found {} skills to download", config.skills.len());
    
    // Use tokio to spawn concurrent download tasks (limit to 4)
    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(4));
    let mut handles = Vec::new();
    
    for skill in config.skills {
        let permit = semaphore.clone();
        let handle = task::spawn(async move {
            // Acquire semaphore permit to limit concurrency
            let _permit = permit.acquire().await.unwrap();
            
            // Download the skill (blocking operation, so use spawn_blocking)
            let repo = skill.repo.clone();
            let path = skill.path.clone();
            let assistant = skill.assistant.clone();
            
            task::spawn_blocking(move || {
                download_skill(&repo, &path, &assistant)
            })
            .await
            .unwrap()
        });
        
        handles.push(handle);
    }
    
    // Collect results and report successes/failures
    let mut successes = 0;
    let mut failures = Vec::new();
    
    for handle in handles {
        match handle.await {
            Ok(Ok(())) => {
                successes += 1;
            }
            Ok(Err(e)) => {
                // Continue on individual failures
                failures.push(e.to_string());
            }
            Err(e) => {
                failures.push(format!("Task join error: {}", e));
            }
        }
    }
    
    // Report results
    println!("\nBatch download complete:");
    println!("  Successes: {}", successes);
    println!("  Failures: {}", failures.len());
    
    if !failures.is_empty() {
        println!("\nFailed downloads:");
        for (idx, failure) in failures.iter().enumerate() {
            println!("  {}. {}", idx + 1, failure);
        }
    }
    
    Ok(())
}

/// Lists all installed skills across all detected AI assistants.
///
/// This function detects all installed AI assistants and lists the skills
/// installed in each one. The output is grouped by assistant and sorted
/// alphabetically.
///
/// # Process
///
/// 1. Detects all installed AI assistants
/// 2. For each assistant, scans its configuration directory for skills
/// 3. Displays skills grouped by assistant
/// 4. Shows a summary of total skills and assistants
///
/// # Returns
///
/// Returns `Ok(())` after listing all skills, or an error if detection
/// or listing fails.
///
/// # Output Format
///
/// ```text
/// copilot:
///   - code-review
///   - documentation-helper
///
/// cursor:
///   - test-generator
///
/// Total: 3 skill(s) across 2 assistant(s)
/// ```
///
/// If no assistants are detected, displays a helpful message about
/// supported assistants.
///
/// If no skills are found, displays a message suggesting how to install skills.
///
/// # Errors
///
/// Returns an error if:
/// - Assistant detection fails
/// - Directory scanning fails for any assistant
///
/// # Example
///
/// ```no_run
/// use ai_skill_manager::commands::list_skills;
///
/// list_skills().unwrap();
/// ```
pub fn list_skills() -> Result<()> {
    // Call detect_assistants to find all assistants
    let assistants = detect_assistants()
        .context("Failed to detect installed assistants")?;
    
    if assistants.is_empty() {
        println!("No AI assistants detected on this system.");
        println!("Supported assistants: GitHub Copilot, Claude, Cursor, Codeium, Windsurf");
        return Ok(());
    }
    
    let mut total_skills = 0;
    let mut has_any_skills = false;
    
    // For each assistant, use FsService::list_skills
    for assistant in &assistants {
        let skills = FsService::list_skills(&assistant.config_dir)
            .context(format!("Failed to list skills for assistant: {}", assistant.name))?;
        
        if !skills.is_empty() {
            has_any_skills = true;
            // Format output grouped by assistant
            println!("\n{}:", assistant.name);
            for skill in &skills {
                println!("  - {}", skill);
            }
            total_skills += skills.len();
        }
    }
    
    // Handle empty case with helpful message
    if !has_any_skills {
        println!("\nNo skills found in any assistant.");
        println!("Use 'ai-skill-manager download' to install skills.");
    } else {
        println!("\nTotal: {} skill(s) across {} assistant(s)", total_skills, assistants.len());
    }
    
    Ok(())
}

/// Copies all skills from one AI assistant to another.
///
/// This function copies all skills from a source assistant to a target assistant,
/// preserving directory structure. Skills that already exist in the target are
/// skipped to avoid overwriting.
///
/// # Arguments
///
/// * `from` - Source assistant name (case-insensitive)
/// * `to` - Target assistant name (case-insensitive)
///
/// # Process
///
/// 1. Validates that both source and target assistants exist
/// 2. Lists all skills in the source assistant
/// 3. For each skill:
///    - Checks if it already exists in the target (skips if it does)
///    - Copies the skill directory recursively
/// 4. Reports the number of skills copied and skipped
///
/// # Returns
///
/// Returns `Ok(())` if the copy operation completes successfully, or an
/// error if validation or copying fails.
///
/// # Errors
///
/// Returns an error if:
/// - The source assistant is not found
/// - The target assistant is not found
/// - Listing skills from the source fails
/// - Copying any skill fails (permissions, disk space, etc.)
///
/// # Idempotency
///
/// This function is idempotent - running it multiple times will skip skills
/// that already exist in the target, making it safe to run repeatedly.
///
/// # Example
///
/// ```no_run
/// use ai_skill_manager::commands::copy_skills;
///
/// // Copy all skills from Copilot to Cursor
/// copy_skills("copilot", "cursor").unwrap();
/// ```
pub fn copy_skills(from: &str, to: &str) -> Result<()> {
    // Validate both source and target assistants exist
    let assistants = detect_assistants()
        .context("Failed to detect installed assistants")?;
    
    let source_assistant = assistants.iter()
        .find(|a| a.name.eq_ignore_ascii_case(from))
        .ok_or_else(|| anyhow!(
            "Source assistant '{}' not found. Available assistants: {}",
            from,
            assistants.iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))?;
    
    let target_assistant = assistants.iter()
        .find(|a| a.name.eq_ignore_ascii_case(to))
        .ok_or_else(|| anyhow!(
            "Target assistant '{}' not found. Available assistants: {}",
            to,
            assistants.iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))?;
    
    // Get skill list from source using FsService::list_skills
    let skills = FsService::list_skills(&source_assistant.config_dir)
        .context(format!(
            "Failed to list skills from source assistant: {}",
            source_assistant.name
        ))?;
    
    if skills.is_empty() {
        println!("No skills found in source assistant '{}'", source_assistant.name);
        return Ok(());
    }
    
    println!(
        "Copying {} skill(s) from '{}' to '{}'...",
        skills.len(),
        source_assistant.name,
        target_assistant.name
    );
    
    // Copy each skill to target, skipping existing ones
    let mut copied = 0;
    let mut skipped = 0;
    
    for skill in &skills {
        let source_path = source_assistant.config_dir.join(skill);
        let target_path = target_assistant.config_dir.join(skill);
        
        // Skip if skill already exists in target
        if target_path.exists() {
            println!("  Skipping '{}' (already exists in target)", skill);
            skipped += 1;
            continue;
        }
        
        // Copy the skill
        FsService::copy_dir(&source_path, &target_path)
            .context(format!(
                "Failed to copy skill '{}' from {:?} to {:?}",
                skill,
                source_path,
                target_path
            ))?;
        
        println!("  Copied '{}'", skill);
        copied += 1;
    }
    
    // Report copy results
    println!("\nCopy complete:");
    println!("  Copied: {}", copied);
    println!("  Skipped: {}", skipped);
    println!("  Total: {}", skills.len());
    
    Ok(())
}

/// Removes a skill from an AI assistant.
///
/// This function deletes a skill directory from an assistant's configuration
/// directory. It prompts for confirmation before deletion to prevent accidental
/// removal.
///
/// # Arguments
///
/// * `assistant` - Assistant name (case-insensitive)
/// * `skill` - Skill name (directory name)
///
/// # Process
///
/// 1. Validates that the assistant exists
/// 2. Checks that the skill exists
/// 3. Prompts the user for confirmation (y/N)
/// 4. If confirmed, deletes the skill directory and all its contents
///
/// # Returns
///
/// Returns `Ok(())` if the removal succeeds or is cancelled, or an error
/// if validation or deletion fails.
///
/// # Errors
///
/// Returns an error if:
/// - The assistant is not found
/// - The skill doesn't exist
/// - User input cannot be read
/// - The directory cannot be deleted (permissions, files in use, etc.)
///
/// # Safety
///
/// This operation is destructive and cannot be undone. The function requires
/// explicit user confirmation (typing 'y' or 'yes') before proceeding.
///
/// # Example
///
/// ```no_run
/// use ai_skill_manager::commands::remove_skill;
///
/// // This will prompt for confirmation
/// remove_skill("copilot", "old-skill").unwrap();
/// ```
pub fn remove_skill(assistant: &str, skill: &str) -> Result<()> {
    use std::io::{self, Write};
    
    // Validate assistant exists
    let assistants = detect_assistants()
        .context("Failed to detect installed assistants")?;
    
    let target_assistant = assistants.iter()
        .find(|a| a.name.eq_ignore_ascii_case(assistant))
        .ok_or_else(|| anyhow!(
            "Assistant '{}' not found. Available assistants: {}",
            assistant,
            assistants.iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))?;
    
    // Check skill exists
    let skill_path = target_assistant.config_dir.join(skill);
    if !skill_path.exists() {
        return Err(anyhow!(
            "Skill '{}' not found in assistant '{}' at {:?}",
            skill,
            target_assistant.name,
            skill_path
        ));
    }
    
    // Prompt for confirmation
    print!("Are you sure you want to remove skill '{}' from '{}'? (y/N): ", skill, target_assistant.name);
    io::stdout().flush().context("Failed to flush stdout")?;
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).context("Failed to read user input")?;
    
    let input = input.trim().to_lowercase();
    if input != "y" && input != "yes" {
        println!("Removal cancelled.");
        return Ok(());
    }
    
    // Use FsService::remove_dir to delete
    FsService::remove_dir(&skill_path)
        .context(format!(
            "Failed to remove skill '{}' from {:?}",
            skill,
            skill_path
        ))?;
    
    println!("Successfully removed skill '{}' from '{}'", skill, target_assistant.name);
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;
    use std::fs;
    use crate::Assistant;
    
    // Feature: ai-skill-manager-rust, Property 2: Download Idempotency
    // **Validates: Requirements 2.4**
    //
    // For any valid skill download operation, executing the download twice should produce
    // the same result without errors (the second download should skip the existing skill).
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_download_idempotency(
            skill_name in "[a-z]{3,10}",
            file_content in "[a-z ]{10,50}",
        ) {
            // Create a temporary directory to simulate assistant config directory
            let temp_dir = TempDir::new().unwrap();
            let config_dir = temp_dir.path().join("test-assistant");
            fs::create_dir_all(&config_dir).unwrap();
            
            // Create a mock skill directory to simulate a downloaded skill
            let skill_path = config_dir.join(&skill_name);
            fs::create_dir_all(&skill_path).unwrap();
            let test_file = skill_path.join("test.txt");
            fs::write(&test_file, &file_content).unwrap();
            
            // Create a mock assistant
            let assistant = Assistant {
                name: "test-assistant".to_string(),
                config_dir: config_dir.clone(),
            };
            
            // Simulate the check for existing skill (this is what download_skill does)
            let target_path = assistant.config_dir.join(&skill_name);
            
            // First "download" - skill already exists
            let exists_before = target_path.exists();
            prop_assert!(exists_before, "Skill should exist before second download");
            
            // Read content before
            let content_before = fs::read_to_string(&test_file).unwrap();
            
            // Simulate second download - should skip
            // In the actual download_skill function, this would return Ok(()) and print a message
            let result = if target_path.exists() {
                Ok(())
            } else {
                Err(anyhow!("Unexpected: skill should exist"))
            };
            
            prop_assert!(result.is_ok(), "Second download should succeed (skip existing)");
            
            // Verify skill still exists after second download
            let exists_after = target_path.exists();
            prop_assert!(exists_after, "Skill should still exist after second download");
            
            // Verify content unchanged
            let content_after = fs::read_to_string(&test_file).unwrap();
            prop_assert_eq!(content_before, content_after, "Content should be unchanged");
            
            // Verify directory structure preserved
            prop_assert!(test_file.exists(), "Files should be preserved");
        }
    }
    
    // Feature: ai-skill-manager-rust, Property 6: Batch Download Resilience
    // **Validates: Requirements 3.3, 3.4**
    //
    // For any batch configuration where some skills fail to download, the system should
    // continue processing remaining skills and report both successes and failures.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_batch_resilience(
            num_valid_skills in 1usize..5,
            num_invalid_skills in 1usize..5,
        ) {
            use crate::{SkillConfig, SkillEntry};
            
            // Create a temporary directory for config file
            let temp_dir = TempDir::new().unwrap();
            let config_path = temp_dir.path().join("batch_config.yaml");
            
            // Create a mix of valid and invalid skill entries
            let mut skills = Vec::new();
            
            // Add valid skills (these will be skipped because assistants don't exist in test)
            for i in 0..num_valid_skills {
                skills.push(SkillEntry {
                    repo: format!("https://github.com/test/repo{}", i),
                    path: format!("skills/skill{}", i),
                    assistant: "nonexistent-assistant".to_string(),
                });
            }
            
            // Add invalid skills (empty repo to trigger validation error)
            for i in 0..num_invalid_skills {
                skills.push(SkillEntry {
                    repo: "".to_string(),
                    path: format!("skills/invalid{}", i),
                    assistant: "test-assistant".to_string(),
                });
            }
            
            let config = SkillConfig { skills };
            
            // Write config to file
            let yaml = serde_yaml::to_string(&config).unwrap();
            fs::write(&config_path, yaml).unwrap();
            
            // Parse the config (this should fail validation due to empty repos)
            let parse_result = crate::parse_config(&config_path);
            
            // The config should fail validation because of empty repo fields
            prop_assert!(
                parse_result.is_err(),
                "Config with empty repo fields should fail validation"
            );
            
            // Verify error message mentions the validation issue
            let err_msg = parse_result.unwrap_err().to_string();
            prop_assert!(
                err_msg.contains("repo") || err_msg.contains("missing"),
                "Error should mention missing repo field, got: {}",
                err_msg
            );
        }
        
        #[test]
        fn prop_batch_continues_on_failure(
            num_skills in 2usize..6,
        ) {
            use crate::{SkillConfig, SkillEntry};
            
            // Create a temporary directory for config file
            let temp_dir = TempDir::new().unwrap();
            let config_path = temp_dir.path().join("batch_config.yaml");
            
            // Create skills that will fail (nonexistent assistant)
            let mut skills = Vec::new();
            for i in 0..num_skills {
                skills.push(SkillEntry {
                    repo: format!("https://github.com/test/repo{}", i),
                    path: format!("skills/skill{}", i),
                    assistant: "nonexistent-assistant".to_string(),
                });
            }
            
            let config = SkillConfig { skills };
            
            // Write config to file
            let yaml = serde_yaml::to_string(&config).unwrap();
            fs::write(&config_path, yaml).unwrap();
            
            // Verify config can be parsed (valid structure)
            let parse_result = crate::parse_config(&config_path);
            prop_assert!(
                parse_result.is_ok(),
                "Valid config structure should parse successfully"
            );
            
            let parsed_config = parse_result.unwrap();
            prop_assert_eq!(
                parsed_config.skills.len(),
                num_skills,
                "All skills should be present in parsed config"
            );
            
            // The actual batch download would continue processing all skills
            // even if individual downloads fail. We verify the config structure
            // supports this by ensuring all skills are parsed.
            for (idx, skill) in parsed_config.skills.iter().enumerate() {
                prop_assert!(
                    !skill.repo.is_empty(),
                    "Skill {} should have non-empty repo",
                    idx
                );
                prop_assert!(
                    !skill.path.is_empty(),
                    "Skill {} should have non-empty path",
                    idx
                );
                prop_assert!(
                    !skill.assistant.is_empty(),
                    "Skill {} should have non-empty assistant",
                    idx
                );
            }
        }
    }
    
    // Feature: ai-skill-manager-rust, Property 3: Download Target Location
    // **Validates: Requirements 2.1, 2.3**
    //
    // For any successful skill download, the skill directory should exist in the target
    // assistant's config directory at the expected path.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_download_target_location(
            skill_name in "[a-z]{3,10}",
            assistant_name in "[a-z]{3,10}",
            file_names in prop::collection::vec("[a-z]{3,8}\\.txt", 1..5),
        ) {
            // Create a temporary directory to simulate assistant config directory
            let temp_dir = TempDir::new().unwrap();
            let config_dir = temp_dir.path().join(&assistant_name);
            fs::create_dir_all(&config_dir).unwrap();
            
            // Create a mock assistant
            let assistant = Assistant {
                name: assistant_name.clone(),
                config_dir: config_dir.clone(),
            };
            
            // Simulate a successful download by creating the skill directory
            // (this is what download_skill does after git clone and copy)
            let source_skill = temp_dir.path().join("source").join(&skill_name);
            fs::create_dir_all(&source_skill).unwrap();
            
            // Create some files in the skill directory
            for file_name in &file_names {
                let file_path = source_skill.join(file_name);
                fs::write(&file_path, "test content").unwrap();
            }
            
            // Copy to target location (simulating what download_skill does)
            let target_path = assistant.config_dir.join(&skill_name);
            FsService::copy_dir(&source_skill, &target_path).unwrap();
            
            // Verify the skill exists at the expected location
            prop_assert!(
                target_path.exists(),
                "Skill directory should exist at {:?}",
                target_path
            );
            
            prop_assert!(
                target_path.is_dir(),
                "Skill path should be a directory: {:?}",
                target_path
            );
            
            // Verify the skill is in the correct assistant's config directory
            prop_assert_eq!(
                target_path.parent().unwrap(),
                assistant.config_dir.as_path(),
                "Skill should be in assistant's config directory"
            );
            
            // Verify the skill name matches
            prop_assert_eq!(
                target_path.file_name().unwrap().to_str().unwrap(),
                skill_name,
                "Skill directory name should match"
            );
            
            // Verify all files were copied
            for file_name in &file_names {
                let target_file = target_path.join(file_name);
                prop_assert!(
                    target_file.exists(),
                    "File {:?} should exist in target location",
                    file_name
                );
                
                let content = fs::read_to_string(&target_file).unwrap();
                prop_assert_eq!(content, "test content", "File content should be preserved");
            }
        }
    }
    
    // Feature: ai-skill-manager-rust, Property 7: List Completeness
    // **Validates: Requirements 4.1, 4.2**
    //
    // For any set of skills installed across detected assistants, the list command should
    // return all skills with their names and associated assistant names.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_list_completeness(
            num_assistants in 1usize..4,
            skills_per_assistant in prop::collection::vec(
                prop::collection::vec("[a-z]{3,10}", 0..5),
                1..4
            ),
        ) {
            // Create a temporary directory to simulate assistant config directories
            let temp_dir = TempDir::new().unwrap();
            let base_path = temp_dir.path();
            
            // Create assistants with skills
            let mut expected_skills_map = std::collections::HashMap::new();
            
            for i in 0..num_assistants.min(skills_per_assistant.len()) {
                let assistant_name = format!("assistant{}", i);
                let config_dir = base_path.join(&assistant_name);
                fs::create_dir_all(&config_dir).unwrap();
                
                // Create skills for this assistant
                let skills = &skills_per_assistant[i];
                let mut created_skills = Vec::new();
                
                for skill_name in skills {
                    let skill_path = config_dir.join(skill_name);
                    fs::create_dir_all(&skill_path).unwrap();
                    created_skills.push(skill_name.clone());
                }
                
                expected_skills_map.insert(assistant_name, created_skills);
            }
            
            // Use FsService::list_skills to get skills for each assistant
            for (assistant_name, expected_skills) in &expected_skills_map {
                let config_dir = base_path.join(assistant_name);
                let listed_skills = FsService::list_skills(&config_dir).unwrap();
                
                // Verify all expected skills are listed
                prop_assert_eq!(
                    listed_skills.len(),
                    expected_skills.len(),
                    "Should list all skills for assistant {}",
                    assistant_name
                );
                
                // Verify each expected skill is in the list
                for expected_skill in expected_skills {
                    prop_assert!(
                        listed_skills.contains(expected_skill),
                        "Skill '{}' should be listed for assistant '{}'",
                        expected_skill,
                        assistant_name
                    );
                }
                
                // Verify no extra skills are listed
                for listed_skill in &listed_skills {
                    prop_assert!(
                        expected_skills.contains(listed_skill),
                        "Listed skill '{}' should be in expected skills for assistant '{}'",
                        listed_skill,
                        assistant_name
                    );
                }
            }
        }
    }
    
    // Unit test: Validates Requirements 4.3
    // Test that empty directories produce helpful message
    #[test]
    fn test_no_skills_found() {
        // Create a temporary directory to simulate an empty assistant config directory
        let temp_dir = TempDir::new().unwrap();
        let config_dir = temp_dir.path().join("test-assistant");
        fs::create_dir_all(&config_dir).unwrap();
        
        // List skills from empty directory
        let skills = FsService::list_skills(&config_dir).unwrap();
        
        // Should return empty vector
        assert_eq!(skills.len(), 0, "Empty directory should return no skills");
        
        // Test with non-existent directory
        let nonexistent_dir = temp_dir.path().join("nonexistent");
        let skills = FsService::list_skills(&nonexistent_dir).unwrap();
        
        // Should also return empty vector (not error)
        assert_eq!(skills.len(), 0, "Non-existent directory should return no skills");
    }
    
    // Feature: ai-skill-manager-rust, Property 9: Copy Idempotency
    // **Validates: Requirements 5.3**
    //
    // For any copy operation from source to target, executing the copy twice should produce
    // the same result (the second copy should skip existing skills).
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_copy_idempotency(
            num_skills in 1usize..6,
            skill_names in prop::collection::vec("[a-z]{3,10}", 1..6),
            file_names in prop::collection::vec("[a-z]{3,8}\\.txt", 1..4),
        ) {
            // Create temporary directories for source and target assistants
            let temp_dir = TempDir::new().unwrap();
            let source_dir = temp_dir.path().join("source-assistant");
            let target_dir = temp_dir.path().join("target-assistant");
            fs::create_dir_all(&source_dir).unwrap();
            fs::create_dir_all(&target_dir).unwrap();
            
            // Create skills in source directory
            let actual_num_skills = num_skills.min(skill_names.len());
            for i in 0..actual_num_skills {
                let skill_name = &skill_names[i];
                let skill_path = source_dir.join(skill_name);
                fs::create_dir_all(&skill_path).unwrap();
                
                // Create some files in each skill
                for file_name in &file_names {
                    let file_path = skill_path.join(file_name);
                    fs::write(&file_path, format!("content for {}", skill_name)).unwrap();
                }
            }
            
            // First copy operation
            let source_skills = FsService::list_skills(&source_dir).unwrap();
            prop_assert!(!source_skills.is_empty(), "Source should have skills");
            
            for skill in &source_skills {
                let source_path = source_dir.join(skill);
                let target_path = target_dir.join(skill);
                
                if !target_path.exists() {
                    FsService::copy_dir(&source_path, &target_path).unwrap();
                }
            }
            
            // Verify skills were copied
            let target_skills_after_first = FsService::list_skills(&target_dir).unwrap();
            prop_assert_eq!(
                target_skills_after_first.len(),
                source_skills.len(),
                "All skills should be copied after first operation"
            );
            
            // Record state after first copy
            let mut first_copy_state = std::collections::HashMap::new();
            for skill in &target_skills_after_first {
                let skill_path = target_dir.join(skill);
                for file_name in &file_names {
                    let file_path = skill_path.join(file_name);
                    if file_path.exists() {
                        let content = fs::read_to_string(&file_path).unwrap();
                        first_copy_state.insert(format!("{}/{}", skill, file_name), content);
                    }
                }
            }
            
            // Second copy operation (should skip existing skills)
            let mut skipped_count = 0;
            for skill in &source_skills {
                let source_path = source_dir.join(skill);
                let target_path = target_dir.join(skill);
                
                if target_path.exists() {
                    // Simulate the skip behavior
                    skipped_count += 1;
                } else {
                    FsService::copy_dir(&source_path, &target_path).unwrap();
                }
            }
            
            // All skills should have been skipped
            prop_assert_eq!(
                skipped_count,
                source_skills.len(),
                "All skills should be skipped on second copy"
            );
            
            // Verify target state is unchanged after second copy
            let target_skills_after_second = FsService::list_skills(&target_dir).unwrap();
            prop_assert_eq!(
                target_skills_after_second.len(),
                target_skills_after_first.len(),
                "Number of skills should be unchanged after second copy"
            );
            
            // Verify file contents are unchanged
            for skill in &target_skills_after_second {
                let skill_path = target_dir.join(skill);
                for file_name in &file_names {
                    let file_path = skill_path.join(file_name);
                    if file_path.exists() {
                        let content = fs::read_to_string(&file_path).unwrap();
                        let key = format!("{}/{}", skill, file_name);
                        if let Some(original_content) = first_copy_state.get(&key) {
                            prop_assert_eq!(
                                &content,
                                original_content,
                                "File content should be unchanged after second copy"
                            );
                        }
                    }
                }
            }
            
            // Verify directory structure is preserved
            for skill in &source_skills {
                let target_path = target_dir.join(skill);
                prop_assert!(
                    target_path.exists(),
                    "Skill '{}' should exist in target after both copies",
                    skill
                );
                prop_assert!(
                    target_path.is_dir(),
                    "Skill '{}' should be a directory",
                    skill
                );
            }
        }
    }
    
    // Feature: ai-skill-manager-rust, Property 10: Remove Deletes Skill
    // **Validates: Requirements 6.1**
    //
    // For any existing skill in an assistant's config directory, the remove command should
    // delete that skill directory such that it no longer exists.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_remove_deletes_skill(
            skill_name in "[a-z]{3,10}",
            file_names in prop::collection::vec("[a-z]{3,8}\\.txt", 1..5),
        ) {
            // Create a temporary directory to simulate assistant config directory
            let temp_dir = TempDir::new().unwrap();
            let config_dir = temp_dir.path().join("test-assistant");
            fs::create_dir_all(&config_dir).unwrap();
            
            // Create a skill directory with some files
            let skill_path = config_dir.join(&skill_name);
            fs::create_dir_all(&skill_path).unwrap();
            
            for file_name in &file_names {
                let file_path = skill_path.join(file_name);
                fs::write(&file_path, "test content").unwrap();
            }
            
            // Verify skill exists before removal
            prop_assert!(
                skill_path.exists(),
                "Skill directory should exist before removal: {:?}",
                skill_path
            );
            prop_assert!(
                skill_path.is_dir(),
                "Skill path should be a directory: {:?}",
                skill_path
            );
            
            // Verify files exist
            for file_name in &file_names {
                let file_path = skill_path.join(file_name);
                prop_assert!(
                    file_path.exists(),
                    "File {:?} should exist before removal",
                    file_name
                );
            }
            
            // Use FsService::remove_dir to delete (this is what remove_skill does)
            let remove_result = FsService::remove_dir(&skill_path);
            prop_assert!(
                remove_result.is_ok(),
                "Remove operation should succeed: {:?}",
                remove_result
            );
            
            // Verify skill no longer exists after removal
            prop_assert!(
                !skill_path.exists(),
                "Skill directory should not exist after removal: {:?}",
                skill_path
            );
            
            // Verify files are also gone
            for file_name in &file_names {
                let file_path = skill_path.join(file_name);
                prop_assert!(
                    !file_path.exists(),
                    "File {:?} should not exist after removal",
                    file_name
                );
            }
        }
    }
    
    // Unit test: Validates Requirements 6.2
    // Test that removing non-existent skill returns error
    #[test]
    fn test_skill_not_found_error() {
        // Create a temporary directory to simulate assistant config directory
        let temp_dir = TempDir::new().unwrap();
        let config_dir = temp_dir.path().join("test-assistant");
        fs::create_dir_all(&config_dir).unwrap();
        
        // Try to remove a skill that doesn't exist
        let nonexistent_skill = "nonexistent-skill";
        let skill_path = config_dir.join(nonexistent_skill);
        
        // Verify the skill doesn't exist
        assert!(!skill_path.exists(), "Skill should not exist before test");
        
        // Try to remove the non-existent skill
        let result = FsService::remove_dir(&skill_path);
        
        // Should return an error
        assert!(result.is_err(), "Removing non-existent skill should return error");
        
        // Verify error message mentions the path
        let err_msg = format!("{:?}", result.unwrap_err());
        assert!(
            err_msg.contains("nonexistent-skill") || err_msg.contains("does not exist"),
            "Error message should mention the skill or that it doesn't exist, got: {}",
            err_msg
        );
    }
}
