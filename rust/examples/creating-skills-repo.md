# Creating a Skills Repository

This guide explains how to create and organize a Git repository for AI assistant skills that can be used with the AI Skill Manager.

## Repository Structure

A skills repository should be organized with clear directory structure:

```
my-ai-skills/
├── README.md
├── skills/
│   ├── code-review/
│   │   ├── README.md
│   │   ├── prompt.md
│   │   └── config.json
│   ├── documentation/
│   │   ├── README.md
│   │   ├── prompt.md
│   │   └── config.json
│   └── testing/
│       ├── README.md
│       ├── prompt.md
│       └── config.json
└── prompts/
    ├── refactoring/
    │   └── prompt.md
    └── security/
        └── prompt.md
```

## Skill Directory Contents

Each skill directory should contain:

### 1. README.md (Required)

Describes what the skill does and how to use it:

```markdown
# Code Review Skill

This skill helps AI assistants perform thorough code reviews.

## Features

- Checks for common bugs and anti-patterns
- Suggests performance improvements
- Validates code style and conventions
- Identifies security vulnerabilities

## Usage

Activate this skill when reviewing pull requests or code changes.

## Supported Languages

- JavaScript/TypeScript
- Python
- Rust
- Go
```

### 2. prompt.md (Required)

Contains the actual prompt or instructions for the AI:

```markdown
You are an expert code reviewer. When reviewing code:

1. Check for bugs and logical errors
2. Identify security vulnerabilities
3. Suggest performance improvements
4. Verify code follows best practices
5. Check for proper error handling
6. Ensure code is well-documented

Be constructive and specific in your feedback.
```

### 3. config.json (Optional)

Configuration specific to the skill:

```json
{
  "name": "code-review",
  "version": "1.0.0",
  "description": "Comprehensive code review assistant",
  "languages": ["javascript", "typescript", "python", "rust"],
  "tags": ["review", "quality", "security"]
}
```

## Creating Your Repository

### Step 1: Initialize Repository

```bash
mkdir my-ai-skills
cd my-ai-skills
git init
```

### Step 2: Create Directory Structure

```bash
mkdir -p skills/code-review
mkdir -p skills/documentation
mkdir -p skills/testing
```

### Step 3: Add Skills

Create files for each skill:

```bash
# Code review skill
cat > skills/code-review/README.md << 'EOF'
# Code Review Skill
Helps perform thorough code reviews.
EOF

cat > skills/code-review/prompt.md << 'EOF'
You are an expert code reviewer...
EOF
```

### Step 4: Add Repository README

```bash
cat > README.md << 'EOF'
# My AI Skills

A collection of skills for AI coding assistants.

## Available Skills

- **code-review**: Comprehensive code review assistant
- **documentation**: Helps write clear documentation
- **testing**: Assists with test generation

## Installation

Use the AI Skill Manager to install these skills:

\`\`\`bash
ai-skill-manager download \
  --repo https://github.com/yourusername/my-ai-skills \
  --path skills/code-review \
  --assistant copilot
\`\`\`

## License

MIT
EOF
```

### Step 5: Commit and Push

```bash
git add .
git commit -m "Initial commit: Add code review, documentation, and testing skills"
git remote add origin https://github.com/yourusername/my-ai-skills
git push -u origin main
```

## Best Practices

### 1. Clear Naming

Use descriptive, lowercase names with hyphens:
- ✅ `code-review`
- ✅ `api-documentation`
- ✅ `unit-test-generator`
- ❌ `skill1`
- ❌ `MySkill`

### 2. Comprehensive Documentation

Each skill should have:
- Clear description of what it does
- Usage instructions
- Examples if applicable
- Supported languages/frameworks

### 3. Version Control

Tag releases for stability:

```bash
git tag -a v1.0.0 -m "Release version 1.0.0"
git push origin v1.0.0
```

Users can then reference specific versions:

```yaml
skills:
  - repo: https://github.com/yourusername/my-ai-skills
    path: skills/code-review
    assistant: copilot
    # Optional: specify version
    ref: v1.0.0
```

### 4. Organize by Category

Group related skills:

```
skills/
├── code-quality/
│   ├── code-review/
│   ├── refactoring/
│   └── linting/
├── documentation/
│   ├── api-docs/
│   ├── readme-generator/
│   └── comments/
└── testing/
    ├── unit-tests/
    ├── integration-tests/
    └── test-data/
```

### 5. Include Examples

Add example usage in each skill's README:

```markdown
## Example

**Input:**
\`\`\`python
def calculate(a, b):
    return a + b
\`\`\`

**AI Response:**
"This function could benefit from:
1. Type hints for parameters
2. Docstring explaining purpose
3. Input validation"
```

## Testing Your Skills

### Local Testing

1. Clone your repository locally
2. Test with AI Skill Manager:

```bash
ai-skill-manager download \
  --repo file:///path/to/my-ai-skills \
  --path skills/code-review \
  --assistant copilot
```

3. Verify the skill was installed:

```bash
ai-skill-manager list
```

### Creating Test Configuration

Create a test config file:

```yaml
# test-config.yaml
skills:
  - repo: https://github.com/yourusername/my-ai-skills
    path: skills/code-review
    assistant: copilot
  
  - repo: https://github.com/yourusername/my-ai-skills
    path: skills/documentation
    assistant: copilot
```

Test batch installation:

```bash
ai-skill-manager batch test-config.yaml
```

## Sharing Your Skills

### 1. Public Repository

Make your repository public on GitHub/GitLab:
- Add a clear README
- Include a LICENSE file
- Add topics/tags for discoverability

### 2. Documentation

Create comprehensive documentation:
- Installation instructions
- Usage examples
- Contribution guidelines

### 3. Community

Share your skills:
- Post on relevant forums/communities
- Create blog posts or tutorials
- Submit to skill directories

## Example: Complete Skill

Here's a complete example of a well-structured skill:

**Directory: `skills/api-documentation/`**

**README.md:**
```markdown
# API Documentation Generator

Generates comprehensive API documentation from code.

## Features

- Extracts function signatures and parameters
- Generates usage examples
- Creates markdown documentation
- Supports REST and GraphQL APIs

## Supported Languages

- JavaScript/TypeScript
- Python
- Go

## Usage

Ask the AI to "document this API" or "generate API docs for this code"

## Example

Input:
\`\`\`javascript
function createUser(name, email) {
  // ...
}
\`\`\`

Output:
\`\`\`markdown
## createUser

Creates a new user in the system.

### Parameters

- `name` (string): The user's full name
- `email` (string): The user's email address

### Returns

User object with id, name, and email

### Example

\`\`\`javascript
const user = createUser("John Doe", "john@example.com");
\`\`\`
\`\`\`
```

**prompt.md:**
```markdown
You are an expert technical writer specializing in API documentation.

When documenting APIs:

1. Extract all function/method signatures
2. Document parameters with types and descriptions
3. Describe return values
4. Include usage examples
5. Note any side effects or important behavior
6. Use clear, concise language
7. Follow standard documentation formats (JSDoc, Sphinx, etc.)

Format the documentation in markdown for easy reading.
```

**config.json:**
```json
{
  "name": "api-documentation",
  "version": "1.0.0",
  "description": "Generates comprehensive API documentation",
  "author": "Your Name",
  "languages": ["javascript", "typescript", "python", "go"],
  "tags": ["documentation", "api", "technical-writing"],
  "license": "MIT"
}
```

## Maintenance

### Updating Skills

1. Make changes to skill files
2. Update version in config.json
3. Commit and tag:

```bash
git add .
git commit -m "Update code-review skill: Add security checks"
git tag -a v1.1.0 -m "Version 1.1.0: Enhanced security checks"
git push origin main --tags
```

### Deprecating Skills

If a skill is no longer maintained:

1. Add deprecation notice to README
2. Suggest alternatives
3. Keep the skill available for existing users

```markdown
# Code Review Skill

⚠️ **DEPRECATED**: This skill is no longer maintained. 
Please use [new-code-review](../new-code-review/) instead.
```

## Resources

- [AI Skill Manager Documentation](../README.md)
- [Example Skills Repository](https://github.com/example/ai-skills)
- [Prompt Engineering Guide](https://www.promptingguide.ai/)

## Getting Help

If you have questions about creating skills:
- Open an issue in the AI Skill Manager repository
- Join the community discussions
- Check existing skills repositories for examples
