# Contributing to AI Skill Manager

Thank you for your interest in contributing to AI Skill Manager! This document provides guidelines and information for contributors.

## Table of Contents

1. [Getting Started](#getting-started)
2. [Development Setup](#development-setup)
3. [Code Style](#code-style)
4. [Testing](#testing)
5. [Documentation](#documentation)
6. [Pull Request Process](#pull-request-process)

## Getting Started

### Prerequisites

- Rust 1.75 or later
- Git
- A supported AI assistant installed (for testing)

### Fork and Clone

1. Fork the repository on GitHub
2. Clone your fork:
   ```bash
   git clone https://github.com/yourusername/ai-skill-manager
   cd ai-skill-manager/rust
   ```

3. Add the upstream remote:
   ```bash
   git remote add upstream https://github.com/original/ai-skill-manager
   ```

## Development Setup

### Building the Project

```bash
# Build in debug mode
cargo build

# Build in release mode
cargo build --release
```

### Running Locally

```bash
# Run the CLI
cargo run -- detect
cargo run -- download --repo <url> --path <path> --assistant <name>
cargo run -- list

# Install locally for testing
cargo install --path .
```

### Project Structure

```
rust/
├── src/
│   ├── lib.rs           # Library entry point
│   ├── main.rs          # CLI entry point
│   ├── assistant.rs     # Assistant detection
│   ├── git_service.rs   # Git operations
│   ├── config.rs        # Config parsing
│   ├── fs_service.rs    # File system operations
│   └── commands.rs      # Command handlers
├── examples/            # Example configs and docs
├── Cargo.toml          # Dependencies and metadata
└── README.md           # User documentation
```

## Code Style

### Rust Style Guidelines

We follow the official Rust style guidelines:

1. **Formatting**: Use `rustfmt`
   ```bash
   cargo fmt
   ```

2. **Linting**: Use `clippy`
   ```bash
   cargo clippy -- -D warnings
   ```

3. **Naming Conventions**:
   - Types: `PascalCase`
   - Functions: `snake_case`
   - Constants: `SCREAMING_SNAKE_CASE`
   - Modules: `snake_case`

### Documentation Comments

All public items must have documentation comments:

```rust
/// Brief description of what this function does.
///
/// More detailed explanation if needed.
///
/// # Arguments
///
/// * `param1` - Description of param1
/// * `param2` - Description of param2
///
/// # Returns
///
/// Description of return value
///
/// # Errors
///
/// Description of error conditions
///
/// # Example
///
/// ```
/// use ai_skill_manager::function_name;
///
/// let result = function_name(arg1, arg2);
/// ```
pub fn function_name(param1: Type1, param2: Type2) -> Result<ReturnType> {
    // Implementation
}
```

### Error Handling

- Use `anyhow::Result` for functions that can fail
- Add context to errors using `.context()`
- Include relevant information (paths, names) in error messages

```rust
use anyhow::{Context, Result};

pub fn example_function(path: &Path) -> Result<()> {
    std::fs::read_to_string(path)
        .context(format!("Failed to read file: {:?}", path))?;
    Ok(())
}
```

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run property-based tests only
cargo test prop_
```

### Writing Tests

#### Unit Tests

Place unit tests in the same file as the code:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_specific_behavior() {
        // Arrange
        let input = setup_test_data();
        
        // Act
        let result = function_under_test(input);
        
        // Assert
        assert_eq!(result, expected_value);
    }
}
```

#### Property-Based Tests

Use `proptest` for property-based testing:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        
        /// Feature: feature-name, Property N: Property Description
        /// **Validates: Requirements X.Y**
        #[test]
        fn prop_test_name(
            input in "regex_pattern",
        ) {
            // Test property holds for all generated inputs
            let result = function_under_test(&input);
            prop_assert!(result.is_ok());
        }
    }
}
```

### Test Coverage

We aim for high test coverage:

- All public functions should have tests
- Both success and error cases should be tested
- Property-based tests for universal properties
- Unit tests for specific examples and edge cases

## Documentation

### Code Documentation

- All public items must have doc comments
- Include examples in doc comments when helpful
- Document error conditions
- Explain non-obvious behavior

### User Documentation

When adding features, update:

1. `README.md` - User-facing documentation
2. `examples/USAGE.md` - Detailed usage examples
3. Example config files if relevant
4. CLI help text (in `main.rs`)

### Generating Documentation

```bash
# Generate and open documentation
cargo doc --open

# Check for documentation warnings
cargo doc --no-deps
```

## Pull Request Process

### Before Submitting

1. **Run tests**:
   ```bash
   cargo test
   ```

2. **Check formatting**:
   ```bash
   cargo fmt --check
   ```

3. **Run clippy**:
   ```bash
   cargo clippy -- -D warnings
   ```

4. **Update documentation**:
   - Add/update doc comments
   - Update README if needed
   - Add examples if relevant

5. **Test manually**:
   ```bash
   cargo install --path .
   ai-skill-manager detect
   # Test your changes
   ```

### Commit Messages

Use clear, descriptive commit messages:

```
Add support for new assistant

- Implement detection for NewAssistant
- Add platform-specific paths
- Update documentation
- Add tests

Fixes #123
```

Format:
- First line: Brief summary (50 chars or less)
- Blank line
- Detailed description if needed
- Reference issues with "Fixes #123" or "Relates to #456"

### Pull Request Template

When creating a PR, include:

1. **Description**: What does this PR do?
2. **Motivation**: Why is this change needed?
3. **Testing**: How was this tested?
4. **Checklist**:
   - [ ] Tests pass
   - [ ] Code is formatted (`cargo fmt`)
   - [ ] No clippy warnings
   - [ ] Documentation updated
   - [ ] Examples added/updated if needed

### Review Process

1. Maintainers will review your PR
2. Address any feedback or requested changes
3. Once approved, a maintainer will merge your PR

## Adding New Features

### Adding a New Assistant

1. Update `assistant.rs`:
   ```rust
   #[cfg(target_os = "macos")]
   fn get_newassistant_path() -> Option<PathBuf> {
       dirs::home_dir().map(|home| home.join("Library/Application Support/NewAssistant"))
   }
   
   // Add for other platforms too
   ```

2. Add to `get_assistant_paths()`:
   ```rust
   if let Some(path) = get_newassistant_path() {
       paths.push(("newassistant", path));
   }
   ```

3. Update tests to include the new assistant

4. Update documentation:
   - README.md
   - Doc comments
   - Examples

### Adding a New Command

1. Add command to `Commands` enum in `main.rs`
2. Implement handler in `commands.rs`
3. Add command dispatch in `main.rs`
4. Write tests
5. Update documentation

## Getting Help

- **Questions**: Open a GitHub Discussion
- **Bugs**: Open a GitHub Issue
- **Security**: Email security@example.com

## Code of Conduct

Be respectful and constructive in all interactions. We're all here to make this project better.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
