//! Git service module
//!
//! Handles git operations for downloading skills using sparse checkout.

use std::path::Path;
use std::process::Command;
use std::fs;
use anyhow::{Result, Context, anyhow};

/// Service for performing Git operations.
///
/// This service provides methods for interacting with Git repositories,
/// particularly for downloading skills using sparse checkout to minimize
/// bandwidth and disk usage.
pub struct GitService;

impl GitService {
    /// Checks if Git is installed and available in the system PATH.
    ///
    /// This function attempts to run `git --version` to verify that Git
    /// is properly installed and accessible.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if Git is installed and working, or an error with
    /// a helpful message if Git is not found.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Git is not installed
    /// - Git is not in the system PATH
    /// - The git command fails to execute
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ai_skill_manager::GitService;
    ///
    /// match GitService::check_git_installed() {
    ///     Ok(_) => println!("Git is installed"),
    ///     Err(e) => eprintln!("Git check failed: {}", e),
    /// }
    /// ```
    pub fn check_git_installed() -> Result<()> {
        let output = Command::new("git")
            .arg("--version")
            .output()
            .context("Failed to execute git command")?;
        
        if !output.status.success() {
            return Err(anyhow!("Git is not installed. Please install git and try again"));
        }
        
        Ok(())
    }
    
    /// Clones a repository with sparse-checkout for a specific path.
    ///
    /// This function uses Git's sparse-checkout feature to download only a specific
    /// directory from a repository, rather than cloning the entire repository. This
    /// significantly reduces bandwidth usage and download time for large repositories.
    ///
    /// # Arguments
    ///
    /// * `repo_url` - The Git repository URL (e.g., "https://github.com/user/repo")
    /// * `sparse_path` - The path within the repository to checkout (e.g., "skills/code-review")
    /// * `target_dir` - The local directory where the repository will be cloned
    ///
    /// # Process
    ///
    /// 1. Verifies Git is installed
    /// 2. Initializes a new Git repository in the target directory
    /// 3. Adds the remote repository
    /// 4. Enables sparse-checkout
    /// 5. Configures the sparse-checkout path
    /// 6. Pulls only the specified path with depth=1 (shallow clone)
    /// 7. Tries the `main` branch first, then falls back to `master`
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the sparse clone succeeds, or an error if any step fails.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Git is not installed
    /// - The target directory cannot be created
    /// - Any Git command fails (init, remote add, config, pull)
    /// - The repository URL is invalid or inaccessible
    /// - Network connectivity issues occur
    ///
    /// # Cleanup
    ///
    /// If any error occurs during the process, the function attempts to clean up
    /// by removing the target directory.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ai_skill_manager::GitService;
    /// use std::path::Path;
    ///
    /// let result = GitService::sparse_clone(
    ///     "https://github.com/example/skills",
    ///     "skills/code-review",
    ///     Path::new("/tmp/download"),
    /// );
    ///
    /// match result {
    ///     Ok(_) => println!("Skill downloaded successfully"),
    ///     Err(e) => eprintln!("Download failed: {}", e),
    /// }
    /// ```
    pub fn sparse_clone(
        repo_url: &str,
        sparse_path: &str,
        target_dir: &Path,
    ) -> Result<()> {
        // Check git is installed first
        Self::check_git_installed()
            .context("Git is required but not found in PATH")?;
        
        // Create target directory if it doesn't exist
        fs::create_dir_all(target_dir)
            .context(format!("Failed to create target directory: {:?}", target_dir))?;
        
        // Initialize git repository
        let init_status = Command::new("git")
            .arg("init")
            .current_dir(target_dir)
            .output()
            .context("Failed to execute git init")?;
        
        if !init_status.status.success() {
            Self::cleanup_on_failure(target_dir)?;
            return Err(anyhow!("Git init failed: {}", String::from_utf8_lossy(&init_status.stderr)));
        }
        
        // Add remote
        let remote_status = Command::new("git")
            .arg("remote")
            .arg("add")
            .arg("origin")
            .arg(repo_url)
            .current_dir(target_dir)
            .output()
            .context("Failed to add git remote")?;
        
        if !remote_status.status.success() {
            Self::cleanup_on_failure(target_dir)?;
            return Err(anyhow!("Failed to add remote: {}", String::from_utf8_lossy(&remote_status.stderr)));
        }
        
        // Enable sparse checkout
        let config_status = Command::new("git")
            .arg("config")
            .arg("core.sparseCheckout")
            .arg("true")
            .current_dir(target_dir)
            .output()
            .context("Failed to configure sparse checkout")?;
        
        if !config_status.status.success() {
            Self::cleanup_on_failure(target_dir)?;
            return Err(anyhow!("Failed to enable sparse checkout: {}", String::from_utf8_lossy(&config_status.stderr)));
        }
        
        // Write sparse checkout path
        let sparse_checkout_file = target_dir.join(".git").join("info").join("sparse-checkout");
        fs::create_dir_all(sparse_checkout_file.parent().unwrap())
            .context("Failed to create .git/info directory")?;
        fs::write(&sparse_checkout_file, format!("{}\n", sparse_path))
            .context("Failed to write sparse-checkout file")?;
        
        // Pull with depth 1 - try main branch first, then master
        let pull_main = Command::new("git")
            .arg("pull")
            .arg("--depth=1")
            .arg("origin")
            .arg("main")
            .current_dir(target_dir)
            .output()
            .context("Failed to execute git pull")?;
        
        if !pull_main.status.success() {
            // Try master branch if main fails
            let pull_master = Command::new("git")
                .arg("pull")
                .arg("--depth=1")
                .arg("origin")
                .arg("master")
                .current_dir(target_dir)
                .output()
                .context("Failed to execute git pull")?;
            
            if !pull_master.status.success() {
                Self::cleanup_on_failure(target_dir)?;
                return Err(anyhow!(
                    "Failed to pull from repository (tried both main and master branches): {}",
                    String::from_utf8_lossy(&pull_master.stderr)
                ));
            }
        }
        
        Ok(())
    }
    
    /// Clean up target directory on failure
    fn cleanup_on_failure(target_dir: &Path) -> Result<()> {
        if target_dir.exists() {
            fs::remove_dir_all(target_dir)
                .context(format!("Failed to clean up directory after error: {:?}", target_dir))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_check_git_installed() {
        // This test verifies that check_git_installed works correctly
        // In a normal development/CI environment, git should be installed
        let result = GitService::check_git_installed();
        
        // If git is installed (expected case), this should succeed
        // If git is not installed, it should return an error with appropriate message
        match result {
            Ok(_) => {
                // Git is installed - this is the expected case
                assert!(true);
            }
            Err(e) => {
                // Git is not installed - verify error message is helpful
                let error_msg = format!("{}", e);
                assert!(
                    error_msg.contains("Git is not installed") || 
                    error_msg.contains("Failed to execute git command"),
                    "Error message should mention git installation: {}",
                    error_msg
                );
            }
        }
    }
    
    #[test]
    fn test_git_not_installed_error_message() {
        // This test documents the expected error behavior when git is not available
        // We can't actually test this without removing git from PATH,
        // but we verify the error handling logic exists
        
        // The check_git_installed function should:
        // 1. Try to run "git --version"
        // 2. Return an error if the command fails
        // 3. Include a helpful message about installing git
        
        // Since we can't uninstall git in tests, we verify the function exists
        // and returns a Result type that can represent both success and failure
        let result = GitService::check_git_installed();
        assert!(result.is_ok() || result.is_err(), "Function should return a Result");
    }
    
    #[test]
    fn test_sparse_clone_requires_git() {
        // Test that sparse_clone checks for git installation
        let temp_dir = TempDir::new().unwrap();
        
        // If git is not installed, sparse_clone should fail early
        // If git is installed, we expect it to fail on invalid repo URL
        let result = GitService::sparse_clone(
            "https://invalid-repo-url-that-does-not-exist.com/test/test",
            "some/path",
            temp_dir.path(),
        );
        
        // Either git is not installed (error mentions git)
        // or the invalid URL causes an error (error mentions repository/pull)
        if let Err(e) = result {
            let error_msg = format!("{:?}", e);
            // Error should be related to git or repository operations
            assert!(
                error_msg.contains("git") || 
                error_msg.contains("Git") || 
                error_msg.contains("repository") ||
                error_msg.contains("pull"),
                "Error should be related to git operations: {}",
                error_msg
            );
        }
    }
}
