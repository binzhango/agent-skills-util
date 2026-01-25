# AI Skill Manager - Usage Examples

This document provides detailed examples of how to use the AI Skill Manager CLI tool.

## Table of Contents

1. [Getting Started](#getting-started)
2. [Basic Commands](#basic-commands)
3. [Advanced Usage](#advanced-usage)
4. [CI/CD Integration](#cicd-integration)
5. [Troubleshooting](#troubleshooting)

## Getting Started

### First Time Setup

1. **Check if Git is installed:**
   ```bash
   git --version
   ```
   If not installed, download from [git-scm.com](https://git-scm.com/)

2. **Detect your AI assistants:**
   ```bash
   ai-skill-manager detect
   ```
   
   This will show which assistants are installed on your system.

3. **Download your first skill:**
   ```bash
   ai-skill-manager download \
     --repo https://github.com/example/skills \
     --path skills/hello-world \
     --assistant copilot
   ```

## Basic Commands

### 1. Detecting Assistants

**Command:**
```bash
ai-skill-manager detect
```

**Example Output:**
```
Detected AI assistants:

  copilot - "/Users/john/Library/Application Support/github-copilot"
  cursor - "/Users/john/Library/Application Support/Cursor"
  claude - "/Users/john/Library/Application Support/Claude"
```

**Use Case:** Run this before downloading skills to see which assistants are available.

---

### 2. Downloading a Single Skill

**Basic Download:**
```bash
ai-skill-manager download \
  --repo https://github.com/skills-repo/ai-prompts \
  --path prompts/code-review \
  --assistant copilot
```

**Short Form (using aliases):**
```bash
ai-skill-manager download \
  -r https://github.com/skills-repo/ai-prompts \
  -p prompts/code-review \
  -a copilot
```

**What Happens:**
1. Tool checks if Git is installed
2. Validates that the assistant exists
3. Creates a temporary directory
4. Uses Git sparse checkout to download only the specified path
5. Copies the skill to the assistant's config directory
6. Cleans up temporary files

**Example Output:**
```
Downloading skill 'code-review' from https://github.com/skills-repo/ai-prompts...
Successfully installed skill 'code-review' to "/Users/john/Library/Application Support/github-copilot/code-review"
```

---

### 3. Batch Downloading Skills

**Using YAML Config:**
```bash
ai-skill-manager batch my-skills.yaml
```

**Using JSON Config:**
```bash
ai-skill-manager batch my-skills.json
```

**Example YAML Config (`my-skills.yaml`):**
```yaml
skills:
  - repo: https://github.com/org/skills
    path: skills/code-review
    assistant: copilot
  
  - repo: https://github.com/org/skills
    path: skills/documentation
    assistant: copilot
  
  - repo: https://github.com/org/skills
    path: skills/testing
    assistant: cursor
```

**Example Output:**
```
Found 3 skills to download
Downloading skill 'code-review' from https://github.com/org/skills...
Successfully installed skill 'code-review' to "..."
Downloading skill 'documentation' from https://github.com/org/skills...
Successfully installed skill 'documentation' to "..."
Downloading skill 'testing' from https://github.com/org/skills...
Successfully installed skill 'testing' to "..."

Batch download complete:
  Successes: 3
  Failures: 0
```

**Features:**
- Downloads up to 4 skills concurrently for speed
- Continues even if individual downloads fail
- Reports successes and failures at the end

---

### 4. Listing Installed Skills

**Command:**
```bash
ai-skill-manager list
```

**Example Output:**
```
copilot:
  - code-review
  - documentation-helper
  - test-generator

cursor:
  - code-review
  - refactoring-assistant

claude:
  - architecture-advisor

Total: 6 skill(s) across 3 assistant(s)
```

**Use Case:** Check what skills are currently installed before downloading more or copying between assistants.

---

### 5. Copying Skills Between Assistants

**Command:**
```bash
ai-skill-manager copy copilot cursor
```

**What It Does:**
- Copies all skills from Copilot to Cursor
- Skips skills that already exist in Cursor
- Preserves directory structure

**Example Output:**
```
Copying 3 skill(s) from 'copilot' to 'cursor'...
  Skipping 'code-review' (already exists in target)
  Copied 'documentation-helper'
  Copied 'test-generator'

Copy complete:
  Copied: 2
  Skipped: 1
  Total: 3
```

**Use Case:** Quickly set up a new assistant with skills from an existing one.

---

### 6. Removing a Skill

**Command:**
```bash
ai-skill-manager remove copilot old-skill
```

**Interactive Confirmation:**
```
Are you sure you want to remove skill 'old-skill' from 'copilot'? (y/N): y
Successfully removed skill 'old-skill' from 'copilot'
```

**Canceling Removal:**
```
Are you sure you want to remove skill 'old-skill' from 'copilot'? (y/N): n
Removal cancelled.
```

**Use Case:** Clean up skills you no longer need.

---

## Advanced Usage

### Organizing Skills by Category

Create separate config files for different skill categories:

**`dev-skills.yaml`:**
```yaml
skills:
  - repo: https://github.com/org/skills
    path: development/code-review
    assistant: copilot
  
  - repo: https://github.com/org/skills
    path: development/testing
    assistant: copilot
```

**`docs-skills.yaml`:**
```yaml
skills:
  - repo: https://github.com/org/skills
    path: documentation/api-docs
    assistant: copilot
  
  - repo: https://github.com/org/skills
    path: documentation/readme-generator
    assistant: copilot
```

**Download by category:**
```bash
ai-skill-manager batch dev-skills.yaml
ai-skill-manager batch docs-skills.yaml
```

---

### Setting Up Multiple Assistants

**1. Download skills for Copilot:**
```bash
ai-skill-manager batch copilot-skills.yaml
```

**2. Copy to other assistants:**
```bash
ai-skill-manager copy copilot cursor
ai-skill-manager copy copilot claude
```

**3. Verify installation:**
```bash
ai-skill-manager list
```

---

### Handling Existing Skills

When you try to download a skill that already exists:

```bash
ai-skill-manager download \
  -r https://github.com/org/skills \
  -p skills/code-review \
  -a copilot
```

**Output:**
```
Skill 'code-review' already exists at "...", skipping
```

The tool is **idempotent** - running the same download twice is safe and won't cause errors.

---

## CI/CD Integration

### GitHub Actions Example

Create `.github/workflows/setup-skills.yml`:

```yaml
name: Setup AI Skills

on:
  push:
    branches: [main]
  workflow_dispatch:

jobs:
  setup-skills:
    runs-on: ubuntu-latest
    
    steps:
      - uses: actions/checkout@v3
      
      - name: Install AI Skill Manager
        run: cargo install ai-skill-manager
      
      - name: Detect Assistants
        run: ai-skill-manager detect
      
      - name: Download Skills
        run: ai-skill-manager batch .github/skills.yaml
      
      - name: List Installed Skills
        run: ai-skill-manager list
```

---

### Docker Integration

**Dockerfile:**
```dockerfile
FROM rust:1.75 as builder

# Install AI Skill Manager
RUN cargo install ai-skill-manager

FROM debian:bookworm-slim

# Copy binary from builder
COPY --from=builder /usr/local/cargo/bin/ai-skill-manager /usr/local/bin/

# Install git
RUN apt-get update && apt-get install -y git && rm -rf /var/lib/apt/lists/*

# Copy skills configuration
COPY skills.yaml /app/skills.yaml

WORKDIR /app

# Download skills on container start
CMD ["ai-skill-manager", "batch", "skills.yaml"]
```

---

### Shell Script for Team Setup

**`setup-team-skills.sh`:**
```bash
#!/bin/bash

set -e

echo "Setting up AI skills for the team..."

# Check if ai-skill-manager is installed
if ! command -v ai-skill-manager &> /dev/null; then
    echo "Installing ai-skill-manager..."
    cargo install ai-skill-manager
fi

# Detect assistants
echo "Detecting AI assistants..."
ai-skill-manager detect

# Download team skills
echo "Downloading team skills..."
ai-skill-manager batch team-skills.yaml

# Show what was installed
echo "Installed skills:"
ai-skill-manager list

echo "Setup complete!"
```

**Usage:**
```bash
chmod +x setup-team-skills.sh
./setup-team-skills.sh
```

---

## Troubleshooting

### Git Not Found

**Error:**
```
Error: Git is required but not found in PATH
```

**Solution:**
1. Install Git from [git-scm.com](https://git-scm.com/)
2. Verify installation: `git --version`
3. Restart your terminal

---

### Assistant Not Found

**Error:**
```
Error: Assistant 'copilot' not found. Available assistants: cursor, claude
```

**Solution:**
1. Check which assistants are installed: `ai-skill-manager detect`
2. Install the assistant you want to use
3. Use an assistant from the available list

---

### Repository Access Issues

**Error:**
```
Error: Failed to clone skill from repository: https://github.com/private/repo
```

**Solution:**
1. Verify the repository URL is correct
2. Check if the repository is private and requires authentication
3. Set up Git credentials: `git config --global credential.helper store`
4. Try cloning manually first: `git clone <repo-url>`

---

### Skill Path Not Found

**Error:**
```
Error: Skill path 'skills/nonexistent' not found in repository after cloning
```

**Solution:**
1. Verify the path exists in the repository
2. Check the branch (tool uses `main` or `master`)
3. Browse the repository on GitHub to confirm the path

---

### Permission Denied

**Error:**
```
Error: Failed to create directory: Permission denied
```

**Solution:**
1. Check file permissions on the assistant's config directory
2. On macOS/Linux: `ls -la ~/Library/Application\ Support/`
3. You may need to run with appropriate permissions
4. Verify the assistant is properly installed

---

## Tips and Best Practices

### 1. Version Control Your Config Files

Keep your `skills.yaml` or `skills.json` in version control:

```bash
git add skills.yaml
git commit -m "Add team AI skills configuration"
git push
```

This allows your team to share the same skills setup.

---

### 2. Use Descriptive Skill Names

When organizing skills in a repository, use clear, descriptive names:

```
skills/
  ├── code-review/
  ├── documentation-generator/
  ├── test-writer/
  └── refactoring-assistant/
```

---

### 3. Test Before Batch Download

Test individual downloads before creating a batch config:

```bash
# Test one skill first
ai-skill-manager download -r <repo> -p <path> -a copilot

# If successful, add to batch config
```

---

### 4. Regular Cleanup

Periodically review and remove unused skills:

```bash
# List current skills
ai-skill-manager list

# Remove unused ones
ai-skill-manager remove copilot unused-skill
```

---

### 5. Backup Before Major Changes

Before batch operations, list current skills:

```bash
ai-skill-manager list > skills-backup.txt
```

This gives you a record of what was installed.

---

## Getting Help

### Command Help

```bash
# General help
ai-skill-manager --help

# Command-specific help
ai-skill-manager download --help
ai-skill-manager batch --help
ai-skill-manager copy --help
```

### Version Information

```bash
ai-skill-manager --version
```

---

## Additional Resources

- [Main README](../README.md) - Installation and overview
- [Example Configs](.) - Sample YAML and JSON files
- [GitHub Repository](https://github.com/yourusername/ai-skill-manager) - Source code and issues
