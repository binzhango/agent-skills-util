//! File system service module
//!
//! Handles file system operations like copying, removing, and listing directories.

use std::path::Path;
use std::fs;
use anyhow::{Context, Result};
use walkdir::WalkDir;

/// Service for file system operations.
///
/// This service provides methods for common file system operations needed
/// for managing AI assistant skills, including listing, copying, and removing
/// directories.
pub struct FsService;

impl FsService {
    /// Lists all skill directories in an assistant's configuration directory.
    ///
    /// This function scans the specified directory and returns the names of all
    /// subdirectories, which represent installed skills. The results are sorted
    /// alphabetically.
    ///
    /// # Arguments
    ///
    /// * `config_dir` - Path to the assistant's configuration directory
    ///
    /// # Returns
    ///
    /// Returns `Ok(Vec<String>)` containing the names of all skill directories,
    /// or an error if the directory cannot be read. Returns an empty vector if
    /// the directory doesn't exist.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The directory exists but cannot be read (permission issues)
    /// - An entry in the directory cannot be accessed
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ai_skill_manager::FsService;
    /// use std::path::Path;
    ///
    /// let skills = FsService::list_skills(
    ///     Path::new("/Users/john/Library/Application Support/github-copilot")
    /// ).unwrap();
    ///
    /// for skill in skills {
    ///     println!("Found skill: {}", skill);
    /// }
    /// ```
    pub fn list_skills(config_dir: &Path) -> Result<Vec<String>> {
        if !config_dir.exists() {
            return Ok(Vec::new());
        }
        
        let mut skills = Vec::new();
        
        let entries = fs::read_dir(config_dir)
            .context(format!("Failed to read directory: {:?}", config_dir))?;
        
        for entry in entries {
            let entry = entry.context(format!("Failed to read entry in directory: {:?}", config_dir))?;
            let path = entry.path();
            
            if path.is_dir() {
                if let Some(name) = path.file_name() {
                    if let Some(name_str) = name.to_str() {
                        skills.push(name_str.to_string());
                    }
                }
            }
        }
        
        skills.sort();
        Ok(skills)
    }
    
    /// Copies a directory recursively, preserving structure.
    ///
    /// This function performs a deep copy of a directory and all its contents,
    /// including subdirectories and files. The directory structure is preserved
    /// in the target location.
    ///
    /// # Arguments
    ///
    /// * `from` - Source directory path
    /// * `to` - Target directory path (will be created if it doesn't exist)
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the copy succeeds, or an error if any operation fails.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The source directory doesn't exist
    /// - The source path is not a directory
    /// - The target directory cannot be created
    /// - Any file or directory cannot be copied (permission issues, disk full, etc.)
    /// - Error messages include the paths involved for debugging
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ai_skill_manager::FsService;
    /// use std::path::Path;
    ///
    /// FsService::copy_dir(
    ///     Path::new("/source/skill"),
    ///     Path::new("/target/skill"),
    /// ).unwrap();
    /// ```
    pub fn copy_dir(from: &Path, to: &Path) -> Result<()> {
        if !from.exists() {
            anyhow::bail!("Source directory does not exist: {:?}", from);
        }
        
        if !from.is_dir() {
            anyhow::bail!("Source path is not a directory: {:?}", from);
        }
        
        // Create the target directory
        fs::create_dir_all(to)
            .context(format!("Failed to create target directory: {:?}", to))?;
        
        // Walk through the source directory
        for entry in WalkDir::new(from) {
            let entry = entry.context(format!("Failed to read entry while copying from: {:?}", from))?;
            let path = entry.path();
            
            // Calculate relative path from source
            let relative_path = path.strip_prefix(from)
                .context(format!("Failed to calculate relative path for: {:?}", path))?;
            
            let target_path = to.join(relative_path);
            
            if path.is_dir() {
                fs::create_dir_all(&target_path)
                    .context(format!("Failed to create directory: {:?}", target_path))?;
            } else {
                if let Some(parent) = target_path.parent() {
                    fs::create_dir_all(parent)
                        .context(format!("Failed to create parent directory: {:?}", parent))?;
                }
                fs::copy(path, &target_path)
                    .context(format!("Failed to copy file from {:?} to {:?}", path, target_path))?;
            }
        }
        
        Ok(())
    }
    
    /// Removes a directory and all its contents.
    ///
    /// This function deletes a directory and everything inside it. Use with caution
    /// as this operation cannot be undone.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the directory to remove
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the removal succeeds, or an error if it fails.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The directory doesn't exist
    /// - The path is not a directory
    /// - The directory cannot be removed (permission issues, files in use, etc.)
    /// - Error messages include the path for debugging
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ai_skill_manager::FsService;
    /// use std::path::Path;
    ///
    /// FsService::remove_dir(Path::new("/path/to/skill")).unwrap();
    /// ```
    pub fn remove_dir(path: &Path) -> Result<()> {
        if !path.exists() {
            anyhow::bail!("Directory does not exist: {:?}", path);
        }
        
        if !path.is_dir() {
            anyhow::bail!("Path is not a directory: {:?}", path);
        }
        
        fs::remove_dir_all(path)
            .context(format!("Failed to remove directory: {:?}", path))?;
        
        Ok(())
    }
    
    /// Checks if a directory exists.
    ///
    /// This is a convenience function that checks both if a path exists and
    /// if it is a directory.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the path exists and is a directory, `false` otherwise.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use ai_skill_manager::FsService;
    /// use std::path::Path;
    ///
    /// if FsService::dir_exists(Path::new("/path/to/skill")) {
    ///     println!("Skill directory exists");
    /// }
    /// ```
    pub fn dir_exists(path: &Path) -> bool {
        path.exists() && path.is_dir()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use tempfile::TempDir;
    use std::fs;

    // Feature: ai-skill-manager-rust, Property 11: Error Messages Include Context
    // **Validates: Requirements 8.3**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_error_messages_include_paths(
            invalid_path in "[a-z]{5,10}/[a-z]{5,10}/nonexistent",
        ) {
            let path = std::path::PathBuf::from(&invalid_path);
            
            // Test copy_dir with non-existent source
            let result = FsService::copy_dir(&path, &std::path::PathBuf::from("/tmp/target"));
            prop_assert!(result.is_err(), "copy_dir should fail with non-existent source");
            let err_msg = format!("{:?}", result.unwrap_err());
            prop_assert!(err_msg.contains(&invalid_path), "Error message should contain the path: {}", invalid_path);
            
            // Test remove_dir with non-existent path
            let result = FsService::remove_dir(&path);
            prop_assert!(result.is_err(), "remove_dir should fail with non-existent path");
            let err_msg = format!("{:?}", result.unwrap_err());
            prop_assert!(err_msg.contains(&invalid_path), "Error message should contain the path: {}", invalid_path);
            
            // Test list_skills with non-existent directory (should return empty, not error)
            let result = FsService::list_skills(&path);
            prop_assert!(result.is_ok(), "list_skills should return Ok for non-existent directory");
        }
    }
    
    // Feature: ai-skill-manager-rust, Property 8: Copy Preserves Structure
    // **Validates: Requirements 5.1, 5.2**
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        #[test]
        fn prop_copy_preserves_structure(
            dir_names in prop::collection::vec("[a-z]{3,8}", 1..5),
            file_names in prop::collection::vec("[a-z]{3,8}\\.txt", 1..5),
        ) {
            // Create a temporary source directory
            let temp_src = TempDir::new().unwrap();
            let src_path = temp_src.path();
            
            // Create subdirectories
            for dir_name in &dir_names {
                let dir_path = src_path.join(dir_name);
                fs::create_dir_all(&dir_path).unwrap();
            }
            
            // Create files in root and subdirectories
            for file_name in &file_names {
                let file_path = src_path.join(file_name);
                fs::write(&file_path, "test content").unwrap();
                
                // Also create files in subdirectories
                for dir_name in &dir_names {
                    let nested_file = src_path.join(dir_name).join(file_name);
                    fs::write(&nested_file, "nested content").unwrap();
                }
            }
            
            // Create target directory
            let temp_dst = TempDir::new().unwrap();
            let dst_path = temp_dst.path().join("copied");
            
            // Copy the directory
            FsService::copy_dir(src_path, &dst_path).unwrap();
            
            // Verify all directories exist in target
            for dir_name in &dir_names {
                let target_dir = dst_path.join(dir_name);
                prop_assert!(target_dir.exists(), "Directory {:?} should exist in target", dir_name);
                prop_assert!(target_dir.is_dir(), "Path {:?} should be a directory", dir_name);
            }
            
            // Verify all files exist in target with same content
            for file_name in &file_names {
                let target_file = dst_path.join(file_name);
                prop_assert!(target_file.exists(), "File {:?} should exist in target", file_name);
                let content = fs::read_to_string(&target_file).unwrap();
                prop_assert_eq!(content, "test content");
                
                // Verify nested files
                for dir_name in &dir_names {
                    let nested_target = dst_path.join(dir_name).join(file_name);
                    prop_assert!(nested_target.exists(), "Nested file {:?}/{:?} should exist", dir_name, file_name);
                    let nested_content = fs::read_to_string(&nested_target).unwrap();
                    prop_assert_eq!(nested_content, "nested content");
                }
            }
        }
    }
}
