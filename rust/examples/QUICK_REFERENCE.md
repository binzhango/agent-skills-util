# AI Skill Manager - Quick Reference

A quick reference guide for common commands and usage patterns.

## Installation

```bash
cargo install ai-skill-manager
```

## Commands Overview

| Command | Description | Example |
|---------|-------------|---------|
| `detect` | Find installed AI assistants | `ai-skill-manager detect` |
| `download` | Download a single skill | `ai-skill-manager download -r <repo> -p <path> -a <assistant>` |
| `batch` | Download multiple skills | `ai-skill-manager batch config.yaml` |
| `list` | List installed skills | `ai-skill-manager list` |
| `copy` | Copy skills between assistants | `ai-skill-manager copy copilot cursor` |
| `remove` | Remove a skill | `ai-skill-manager remove copilot skill-name` |

## Common Workflows

### First Time Setup

```bash
# 1. Check what's installed
ai-skill-manager detect

# 2. Download a skill
ai-skill-manager download \
  -r https://github.com/example/skills \
  -p skills/code-review \
  -a copilot

# 3. Verify installation
ai-skill-manager list
```

### Team Setup

```bash
# 1. Create team config file (skills.yaml)
cat > skills.yaml << 'EOF'
skills:
  - repo: https://github.com/company/skills
    path: skills/code-review
    assistant: copilot
  - repo: https://github.com/company/skills
    path: skills/testing
    assistant: copilot
EOF

# 2. Install all team skills
ai-skill-manager batch skills.yaml

# 3. Share config with team
git add skills.yaml
git commit -m "Add team AI skills config"
```

### Multi-Assistant Setup

```bash
# 1. Install skills for primary assistant
ai-skill-manager batch copilot-skills.yaml

# 2. Copy to other assistants
ai-skill-manager copy copilot cursor
ai-skill-manager copy copilot claude

# 3. Verify
ai-skill-manager list
```

## Configuration File Examples

### Minimal YAML

```yaml
skills:
  - repo: https://github.com/user/repo
    path: skills/skill-name
    assistant: copilot
```

### Multiple Skills YAML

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

### JSON Format

```json
{
  "skills": [
    {
      "repo": "https://github.com/org/skills",
      "path": "skills/code-review",
      "assistant": "copilot"
    }
  ]
}
```

## Command Options

### Download Command

```bash
ai-skill-manager download [OPTIONS]

Options:
  -r, --repo <REPO>           Git repository URL
  -p, --path <PATH>           Path to skill in repository
  -a, --assistant <ASSISTANT> Target assistant name
  -h, --help                  Print help
```

### Batch Command

```bash
ai-skill-manager batch <CONFIG>

Arguments:
  <CONFIG>  Path to YAML or JSON config file

Options:
  -h, --help  Print help
```

### Copy Command

```bash
ai-skill-manager copy <FROM> <TO>

Arguments:
  <FROM>  Source assistant
  <TO>    Target assistant

Options:
  -h, --help  Print help
```

### Remove Command

```bash
ai-skill-manager remove <ASSISTANT> <SKILL>

Arguments:
  <ASSISTANT>  AI assistant name
  <SKILL>      Skill name

Options:
  -h, --help  Print help
```

## Supported Assistants

| Assistant | Name in CLI | Config Path (macOS) |
|-----------|-------------|---------------------|
| GitHub Copilot | `copilot` | `~/Library/Application Support/github-copilot` |
| Claude | `claude` | `~/Library/Application Support/Claude` |
| Cursor | `cursor` | `~/Library/Application Support/Cursor` |
| Codeium | `codeium` | `~/Library/Application Support/Codeium` |
| Windsurf | `windsurf` | `~/Library/Application Support/Windsurf` |

## Error Messages

| Error | Cause | Solution |
|-------|-------|----------|
| "Git is required but not found" | Git not installed | Install Git from git-scm.com |
| "Assistant 'X' not found" | Assistant not installed | Install the assistant or use a different one |
| "Skill already exists" | Skill already downloaded | This is normal, skill is skipped |
| "Failed to clone skill" | Network/repo issue | Check repo URL and network connection |
| "Permission denied" | File permission issue | Check directory permissions |

## Tips & Tricks

### Check Version

```bash
ai-skill-manager --version
```

### Get Help

```bash
# General help
ai-skill-manager --help

# Command-specific help
ai-skill-manager download --help
```

### Test Config File

```bash
# Validate YAML syntax
python3 -c "import yaml; yaml.safe_load(open('skills.yaml'))"

# Validate JSON syntax
python3 -c "import json; json.load(open('skills.json'))"
```

### Backup Skills List

```bash
ai-skill-manager list > my-skills-backup.txt
```

### Dry Run (Check Before Download)

```bash
# List what would be downloaded
cat skills.yaml

# Check if assistants exist
ai-skill-manager detect
```

## Keyboard Shortcuts

When prompted for confirmation (remove command):
- `y` or `yes` - Confirm action
- `n` or `no` - Cancel action
- `Ctrl+C` - Cancel immediately

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Error occurred |

## Environment Variables

Currently, AI Skill Manager doesn't use environment variables. All configuration is done through command-line arguments or config files.

## File Locations

### Config Files
- Can be anywhere, specified as argument
- Common locations: `./skills.yaml`, `~/.config/ai-skills.yaml`

### Installed Skills
- macOS: `~/Library/Application Support/<assistant>/`
- Linux: `~/.config/<assistant>/`
- Windows: `%APPDATA%/<assistant>/`

## Common Patterns

### Pattern: Install for All Assistants

```bash
# Create config with same skills for all assistants
cat > all-assistants.yaml << 'EOF'
skills:
  - repo: https://github.com/org/skills
    path: skills/code-review
    assistant: copilot
  - repo: https://github.com/org/skills
    path: skills/code-review
    assistant: claude
  - repo: https://github.com/org/skills
    path: skills/code-review
    assistant: cursor
EOF

ai-skill-manager batch all-assistants.yaml
```

### Pattern: Organize by Category

```bash
# Create separate configs
ai-skill-manager batch dev-skills.yaml
ai-skill-manager batch docs-skills.yaml
ai-skill-manager batch test-skills.yaml
```

### Pattern: Update All Skills

```bash
# Remove old versions
ai-skill-manager remove copilot old-skill

# Download new versions
ai-skill-manager batch updated-skills.yaml
```

## Troubleshooting Quick Fixes

### Git Not Found
```bash
# macOS
brew install git

# Ubuntu/Debian
sudo apt-get install git

# Windows
# Download from git-scm.com
```

### Permission Issues
```bash
# Check permissions
ls -la ~/Library/Application\ Support/github-copilot/

# Fix if needed (macOS/Linux)
chmod -R u+w ~/Library/Application\ Support/github-copilot/
```

### Network Issues
```bash
# Test git access
git clone https://github.com/example/repo /tmp/test-clone

# Check if behind proxy
echo $HTTP_PROXY
echo $HTTPS_PROXY
```

## Performance Tips

1. **Batch downloads are faster** - Use config files for multiple skills
2. **Concurrent downloads** - Batch command downloads up to 4 skills at once
3. **Sparse checkout** - Only downloads needed directories, not entire repos
4. **Shallow clones** - Uses `--depth=1` to minimize download size

## Integration Examples

### Shell Script

```bash
#!/bin/bash
set -e

echo "Setting up AI skills..."
ai-skill-manager detect
ai-skill-manager batch team-skills.yaml
echo "Setup complete!"
```

### Makefile

```makefile
.PHONY: setup-skills
setup-skills:
	ai-skill-manager batch skills.yaml

.PHONY: list-skills
list-skills:
	ai-skill-manager list
```

### GitHub Actions

```yaml
- name: Setup AI Skills
  run: |
    cargo install ai-skill-manager
    ai-skill-manager batch .github/skills.yaml
```

## Resources

- [Full Documentation](../README.md)
- [Usage Examples](USAGE.md)
- [Creating Skills](creating-skills-repo.md)
- [Contributing](CONTRIBUTING.md)

## Getting Help

- GitHub Issues: Report bugs or request features
- GitHub Discussions: Ask questions
- Documentation: Check the full README

## Version History

Check the version you're using:
```bash
ai-skill-manager --version
```

See changelog for updates and new features.
