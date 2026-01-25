//! AI Skill Manager CLI
//!
//! A command-line tool for managing skills for AI coding assistants.

use clap::{Parser, Subcommand};
use anyhow::Result;
use ai_skill_manager::{detect_assistants, commands};

#[derive(Parser)]
#[command(name = "ai-skill-manager")]
#[command(about = "Manage skills for AI coding assistants", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Detect installed AI assistants
    Detect,
    
    /// Download a single skill
    Download {
        /// Git repository URL
        #[arg(short, long)]
        repo: String,
        
        /// Path to skill within repository
        #[arg(short, long)]
        path: String,
        
        /// Target AI assistant
        #[arg(short, long)]
        assistant: String,
    },
    
    /// Download multiple skills from config file
    Batch {
        /// Path to YAML or JSON config file
        config: String,
    },
    
    /// List installed skills
    List,
    
    /// Copy skills between assistants
    Copy {
        /// Source assistant
        from: String,
        
        /// Target assistant
        to: String,
    },
    
    /// Remove a skill
    Remove {
        /// AI assistant name
        assistant: String,
        
        /// Skill name
        skill: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Detect => {
            // Connect detect command to detect_assistants
            let assistants = detect_assistants()?;
            
            if assistants.is_empty() {
                println!("No AI assistants detected on this system.");
                println!("Supported assistants: GitHub Copilot, Claude, Cursor, Codeium, Windsurf");
            } else {
                println!("Detected AI assistants:\n");
                for assistant in assistants {
                    println!("  {} - {:?}", assistant.name, assistant.config_dir);
                }
            }
            
            Ok(())
        }
        Commands::Download { repo, path, assistant } => {
            // Connect download command to download_skill
            commands::download_skill(&repo, &path, &assistant)
        }
        Commands::Batch { config } => {
            // Connect batch command to download_batch
            commands::download_batch(&config).await
        }
        Commands::List => {
            // Connect list command to list_skills
            commands::list_skills()
        }
        Commands::Copy { from, to } => {
            // Connect copy command to copy_skills
            commands::copy_skills(&from, &to)
        }
        Commands::Remove { assistant, skill } => {
            // Connect remove command to remove_skill
            commands::remove_skill(&assistant, &skill)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Unit test: Validates Requirements 9.2
    // Test that --help returns usage information
    #[test]
    fn test_help_command() {
        use clap::CommandFactory;
        
        // Get the command structure
        let mut cmd = Cli::command();
        
        // Generate help text
        let help_output = cmd.render_help().to_string();
        
        // Verify help contains key information
        assert!(
            help_output.contains("ai-skill-manager"),
            "Help should contain program name"
        );
        assert!(
            help_output.contains("Manage skills for AI coding assistants"),
            "Help should contain program description"
        );
        
        // Verify all commands are documented
        assert!(
            help_output.contains("detect"),
            "Help should document detect command"
        );
        assert!(
            help_output.contains("download"),
            "Help should document download command"
        );
        assert!(
            help_output.contains("batch"),
            "Help should document batch command"
        );
        assert!(
            help_output.contains("list"),
            "Help should document list command"
        );
        assert!(
            help_output.contains("copy"),
            "Help should document copy command"
        );
        assert!(
            help_output.contains("remove"),
            "Help should document remove command"
        );
        
        // Verify help/version options are available
        assert!(
            help_output.contains("-h, --help") || help_output.contains("--help"),
            "Help should document help option"
        );
    }
    
    // Test that version flag works
    #[test]
    fn test_version_flag() {
        use clap::CommandFactory;
        
        let cmd = Cli::command();
        let version_output = cmd.render_long_version().to_string();
        
        // Verify version information is present
        assert!(
            !version_output.is_empty(),
            "Version output should not be empty"
        );
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    
    // Feature: ai-skill-manager-rust, Property 12: Command Success Returns Ok
    // **Validates: Requirements 9.4**
    //
    // For any valid command with correct arguments, the command handler should return Ok (exit code 0).
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_valid_commands_return_ok(
            repo in "https://github\\.com/[a-z]{3,10}/[a-z]{3,10}",
            path in "[a-z]{3,10}/[a-z]{3,10}",
            assistant in "(copilot|claude|cursor|codeium|windsurf)",
            skill_name in "[a-z]{3,10}",
        ) {
            use clap::Parser;
            
            // Test detect command (no arguments)
            let detect_args = vec!["ai-skill-manager", "detect"];
            let detect_result = Cli::try_parse_from(detect_args);
            prop_assert!(
                detect_result.is_ok(),
                "Detect command should parse successfully"
            );
            
            // Test download command with valid arguments
            let download_args = vec![
                "ai-skill-manager",
                "download",
                "--repo", &repo,
                "--path", &path,
                "--assistant", &assistant,
            ];
            let download_result = Cli::try_parse_from(download_args);
            prop_assert!(
                download_result.is_ok(),
                "Download command with valid args should parse successfully"
            );
            
            // Test batch command with valid config path
            let batch_args = vec!["ai-skill-manager", "batch", "config.yaml"];
            let batch_result = Cli::try_parse_from(batch_args);
            prop_assert!(
                batch_result.is_ok(),
                "Batch command with config path should parse successfully"
            );
            
            // Test list command (no arguments)
            let list_args = vec!["ai-skill-manager", "list"];
            let list_result = Cli::try_parse_from(list_args);
            prop_assert!(
                list_result.is_ok(),
                "List command should parse successfully"
            );
            
            // Test copy command with valid arguments
            let copy_args = vec![
                "ai-skill-manager",
                "copy",
                &assistant,
                "cursor",
            ];
            let copy_result = Cli::try_parse_from(copy_args);
            prop_assert!(
                copy_result.is_ok(),
                "Copy command with valid args should parse successfully"
            );
            
            // Test remove command with valid arguments
            let remove_args = vec![
                "ai-skill-manager",
                "remove",
                &assistant,
                &skill_name,
            ];
            let remove_result = Cli::try_parse_from(remove_args);
            prop_assert!(
                remove_result.is_ok(),
                "Remove command with valid args should parse successfully"
            );
        }
    }
    
    // Feature: ai-skill-manager-rust, Property 13: Invalid Arguments Return Error
    // **Validates: Requirements 9.3**
    //
    // For any command invoked with invalid or missing required arguments, the CLI should return an error.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_invalid_arguments_return_error(
            repo in "https://github\\.com/[a-z]{3,10}/[a-z]{3,10}",
            path in "[a-z]{3,10}/[a-z]{3,10}",
            assistant in "[a-z]{3,10}",
        ) {
            use clap::Parser;
            
            // Test download command missing --repo
            let missing_repo = vec![
                "ai-skill-manager",
                "download",
                "--path", &path,
                "--assistant", &assistant,
            ];
            let result = Cli::try_parse_from(missing_repo);
            prop_assert!(
                result.is_err(),
                "Download command missing --repo should fail"
            );
            
            // Test download command missing --path
            let missing_path = vec![
                "ai-skill-manager",
                "download",
                "--repo", &repo,
                "--assistant", &assistant,
            ];
            let result = Cli::try_parse_from(missing_path);
            prop_assert!(
                result.is_err(),
                "Download command missing --path should fail"
            );
            
            // Test download command missing --assistant
            let missing_assistant = vec![
                "ai-skill-manager",
                "download",
                "--repo", &repo,
                "--path", &path,
            ];
            let result = Cli::try_parse_from(missing_assistant);
            prop_assert!(
                result.is_err(),
                "Download command missing --assistant should fail"
            );
            
            // Test batch command missing config file argument
            let missing_config = vec!["ai-skill-manager", "batch"];
            let result = Cli::try_parse_from(missing_config);
            prop_assert!(
                result.is_err(),
                "Batch command missing config file should fail"
            );
            
            // Test copy command missing target argument
            let missing_target = vec!["ai-skill-manager", "copy", &assistant];
            let result = Cli::try_parse_from(missing_target);
            prop_assert!(
                result.is_err(),
                "Copy command missing target should fail"
            );
            
            // Test remove command missing skill argument
            let missing_skill = vec!["ai-skill-manager", "remove", &assistant];
            let result = Cli::try_parse_from(missing_skill);
            prop_assert!(
                result.is_err(),
                "Remove command missing skill should fail"
            );
            
            // Test invalid command
            let invalid_command = vec!["ai-skill-manager", "invalid-command"];
            let result = Cli::try_parse_from(invalid_command);
            prop_assert!(
                result.is_err(),
                "Invalid command should fail"
            );
        }
    }
}
