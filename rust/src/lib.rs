//! AI Skill Manager Library
//!
//! This library provides functionality for managing skills (prompts and configurations)
//! for AI coding assistants like GitHub Copilot, Claude, Cursor, Codeium, and Windsurf.

pub mod assistant;
pub mod git_service;
pub mod config;
pub mod fs_service;
pub mod commands;

pub use assistant::{Assistant, detect_assistants};
pub use git_service::GitService;
pub use config::{SkillConfig, SkillEntry, parse_config};
pub use fs_service::FsService;
