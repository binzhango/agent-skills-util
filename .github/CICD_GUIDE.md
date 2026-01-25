# CI/CD Guide for AI Skill Manager

This document explains the CI/CD workflow for the AI Skill Manager project, which supports three implementations: Python, Node.js, and Rust.

## Workflow Overview

The CI/CD pipeline is designed to be efficient by only testing and publishing implementations that have changed.

### Change Detection

The workflow uses the `dorny/paths-filter` action to detect which implementations have changes:

- **Python changes**: Detected in `ai_skill_manager/`, `tests/`, `pyproject.toml`, `MANIFEST.in`
- **Node.js changes**: Detected in `src/`, `bin/`, `package.json`, `package-lock.json`, `tsconfig.json`
- **Rust changes**: Detected in `rust/` (excluding `rust/target/`)

### Conditional Testing

Each implementation is tested only if:
1. Changes are detected in that implementation's files, OR
2. A version tag is pushed (e.g., `v1.0.1`)

This means:
- If you only change Python code, only Python tests run
- If you only change Rust code, only Rust tests run
- If you push a tag, all implementations are tested

### Conditional Publishing

Publishing to package registries only happens when:
1. A version tag is pushed (e.g., `v1.0.1`), AND
2. Changes are detected in that implementation

This means:
- **PyPI**: Only publishes if Python files changed
- **npm**: Only publishes if Node.js files changed
- **crates.io**: Only publishes if Rust files changed

## Workflow Jobs

### 1. detect-changes
- Runs first to determine which implementations changed
- Outputs: `python-changed`, `node-changed`, `rust-changed`

### 2. test-python
- Runs if Python changed or on version tags
- Tests on Python 3.11 and 3.12
- Runs linting (ruff), type checking (mypy), and tests (pytest)

### 3. test-node
- Runs if Node.js changed or on version tags
- Tests on Node.js 20 and 22
- Builds TypeScript and runs tests

### 4. test-rust
- Runs if Rust changed or on version tags
- Tests on stable and 1.75.0
- Runs tests, clippy, and formatting checks
- Uses caching for faster builds

### 5. test-integration
- Runs after all test jobs complete
- Only runs if all previous tests passed or were skipped
- Tests package installation for each implementation

### 6. publish-pypi
- Runs only on version tags AND if Python changed
- Publishes to PyPI using trusted publishing

### 7. publish-npm
- Runs only on version tags AND if Node.js changed
- Publishes to npm with provenance

### 8. publish-crates
- Runs only on version tags AND if Rust changed
- Publishes to crates.io

## Release Process

### For a Python-only change:

1. Make changes to Python code
2. Update version in `pyproject.toml`
3. Commit and push to main
4. Create and push a tag:
   ```bash
   git tag v1.0.2
   git push origin v1.0.2
   ```
5. CI will:
   - Detect Python changes
   - Run Python tests
   - Skip Node.js and Rust tests
   - Publish only to PyPI
   - Skip npm and crates.io

### For a Node.js-only change:

1. Make changes to TypeScript code
2. Update version in `package.json`
3. Commit and push to main
4. Create and push a tag:
   ```bash
   git tag v1.0.2
   git push origin v1.0.2
   ```
5. CI will:
   - Detect Node.js changes
   - Run Node.js tests
   - Skip Python and Rust tests
   - Publish only to npm
   - Skip PyPI and crates.io

### For a Rust-only change:

1. Make changes to Rust code
2. Update version in `rust/Cargo.toml`
3. Commit and push to main
4. Create and push a tag:
   ```bash
   git tag v1.0.2
   git push origin v1.0.2
   ```
5. CI will:
   - Detect Rust changes
   - Run Rust tests
   - Skip Python and Node.js tests
   - Publish only to crates.io
   - Skip PyPI and npm

### For changes across multiple implementations:

1. Make changes to multiple implementations
2. Update versions in all affected files:
   - `pyproject.toml` (Python)
   - `package.json` (Node.js)
   - `rust/Cargo.toml` (Rust)
3. Commit and push to main
4. Create and push a tag:
   ```bash
   git tag v1.0.2
   git push origin v1.0.2
   ```
5. CI will:
   - Detect all changes
   - Run all tests
   - Publish to all registries that have changes

## Required Secrets

Configure these secrets in your GitHub repository settings:

- `NPM_TOKEN`: npm authentication token for publishing
- `CARGO_REGISTRY_TOKEN`: crates.io API token for publishing
- PyPI uses trusted publishing (no token needed)

## Benefits of This Approach

1. **Faster CI**: Only tests what changed
2. **Efficient Publishing**: Only publishes updated packages
3. **Cost Savings**: Reduces CI minutes usage
4. **Clear Intent**: Easy to see what changed in each release
5. **Independent Releases**: Each implementation can be released independently

## Troubleshooting

### All tests are skipped on PR

This is expected! Tests only run when:
- Changes are detected in that implementation, OR
- A version tag is pushed

If you want to force all tests to run, push a tag.

### Publishing failed for one implementation

This is fine! Each implementation publishes independently. If one fails, the others will still succeed.

### Change detection not working

Check the `filters` in the `detect-changes` job. Make sure your changed files match the patterns.

## Manual Workflow Dispatch

You can manually trigger the workflow from the GitHub Actions tab if needed. This will run all tests regardless of changes.

## Monitoring

Check the Actions tab in GitHub to see:
- Which jobs ran
- Which jobs were skipped
- Which implementations were published
- Build logs and test results
