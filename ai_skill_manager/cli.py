"""Command-line interface for AI Skill Manager."""

import json

import click

from .manager import SkillManager


@click.group()
@click.version_option()
def cli():
    """AI Skill Manager - Manage skills for different AI coding assistants."""
    pass


@cli.command()
@click.option('--model', '-m', type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target AI model (auto-detected if not specified)')
@click.argument('url')
@click.option('--name', help='Custom name for the skill')
def download(model, url, name):
    """Download a skill from a URL."""
    manager = SkillManager()

    if not model:
        model = manager.detect_model()
        if model:
            click.echo(f"Auto-detected model: {model}")
        else:
            click.echo("Could not auto-detect model. Please specify with --model")
            return

    try:
        manager.download_skill_from_url(url, model, name)
        click.echo(f"✓ Downloaded skill to {model}")
    except Exception as e:
        click.echo(f"✗ {e}", err=True)


@cli.command()
@click.option('--model', '-m', type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target AI model (auto-detected if not specified)')
@click.argument('repo')
@click.argument('path')
@click.option('--name', help='Custom name for the skill')
def github(model, repo, path, name):
    """Download skill from GitHub repository."""
    manager = SkillManager()

    if not model:
        model = manager.detect_model()
        if model:
            click.echo(f"Auto-detected model: {model}")
        else:
            click.echo("Could not auto-detect model. Please specify with --model")
            return

    try:
        manager.download_github_skill(repo, path, model, name)
        click.echo(f"✓ Downloaded skill from GitHub to {model}")
    except Exception as e:
        click.echo(f"✗ {e}", err=True)


@cli.command()
@click.option('--model', '-m', type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target AI model (auto-detected if not specified)')
@click.option('--all', is_flag=True, help='List skills for all models')
def list(model, all):
    """List skills."""
    manager = SkillManager()

    if all:
        for model_name in SkillManager.MODEL_DIRECTORIES.keys():
            skills = manager.list_skills(model_name)
            if skills:
                click.echo(f"\n{model_name}:")
                for skill in skills:
                    click.echo(f"  - {skill}")
    else:
        if not model:
            model = manager.detect_model()
            if model:
                click.echo(f"Auto-detected model: {model}")
            else:
                click.echo("Could not auto-detect model. Please specify with --model")
                return

        skills = manager.list_skills(model)
        if skills:
            click.echo(f"Skills for {model}:")
            for skill in skills:
                click.echo(f"  - {skill}")
        else:
            click.echo(f"No skills found for {model}")


@cli.command()
@click.option('--model', '-m', type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target AI model (auto-detected if not specified)')
@click.argument('skill_name')
def remove(model, skill_name):
    """Remove a skill."""
    manager = SkillManager()

    if not model:
        model = manager.detect_model()
        if model:
            click.echo(f"Auto-detected model: {model}")
        else:
            click.echo("Could not auto-detect model. Please specify with --model")
            return

    if manager.remove_skill(model, skill_name):
        click.echo(f"✓ Removed skill '{skill_name}' from {model}")
    else:
        click.echo(f"✗ Skill '{skill_name}' not found in {model}")


@cli.command()
@click.argument('skill_name')
@click.option('--from', 'source_model', required=True,
              type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Source model')
@click.option('--to', 'target_model', required=True,
              type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target model')
def copy(skill_name, source_model, target_model):
    """Copy skill between models."""
    manager = SkillManager()

    if manager.copy_skill(source_model, target_model, skill_name):
        click.echo(f"✓ Copied skill '{skill_name}' from {source_model} to {target_model}")
    else:
        click.echo(f"✗ Skill '{skill_name}' not found in {source_model}")


@cli.command()
def detect():
    """Detect which AI model is being used."""
    manager = SkillManager()
    detected = manager.detect_model()
    if detected:
        click.echo(f"Detected AI model: {detected}")
    else:
        click.echo("No AI model detected in current project")


@cli.command()
def models():
    """List all supported AI models."""
    manager = SkillManager()
    click.echo("Supported AI models:")
    for model in manager.get_supported_models():
        click.echo(f"  - {model}")


@cli.command('download-selective')
@click.option('--model', '-m', type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target AI model (auto-detected if not specified)')
@click.argument('repo_url')
@click.argument('skill_path')
@click.option('--name', help='Custom name for the skill')
@click.option('--no-deps', is_flag=True, help='Skip dependency installation')
@click.option('--shallow/--no-shallow', default=True, help='Use shallow clone (default: True)')
@click.option('--timeout', type=int, default=300, help='Timeout in seconds (default: 300)')
@click.option('--retries', type=int, default=3, help='Number of retry attempts (default: 3)')
def download_selective(model, repo_url, skill_path, name, no_deps, shallow, timeout, retries):
    """Download a specific skill from a git repository using sparse-checkout."""
    manager = SkillManager()

    if not model:
        model = manager.detect_model()
        if model:
            click.echo(f"Auto-detected model: {model}")
        else:
            click.echo("Could not auto-detect model. Please specify with --model")
            return

    try:
        options = {
            'skillName': name,
            'useShallowClone': shallow,
            'installDependencies': not no_deps,
            'timeout': timeout,
            'retryAttempts': retries
        }

        click.echo(f"Downloading skill '{skill_path}' from {repo_url}...")
        result = manager.download_skill_selective(repo_url, skill_path, model, options)

        if result['success']:
            click.echo(f"✓ Downloaded skill to {model}")
            if result.get('installedDependencies'):
                click.echo(f"  Installed {len(result['installedDependencies'])} dependencies")
        else:
            click.echo(f"✗ {result.get('error', 'Unknown error')}", err=True)
    except Exception as e:
        click.echo(f"✗ {e}", err=True)


@cli.command('download-batch')
@click.option('--model', '-m', type=click.Choice(SkillManager.MODEL_DIRECTORIES.keys()),
              help='Target AI model (auto-detected if not specified)')
@click.argument('config_file', type=click.Path(exists=True))
def download_batch(model, config_file):
    """Download multiple skills from a configuration file."""
    try:
        # Parse and validate config file first
        with open(config_file) as f:
            config = json.load(f)

        if 'skills' not in config:
            click.echo("✗ Configuration file must contain 'skills' array", err=True)
            return

        # Now handle model detection
        manager = SkillManager()

        if not model:
            model = manager.detect_model()
            if model:
                click.echo(f"Auto-detected model: {model}")
            else:
                click.echo("Could not auto-detect model. Please specify with --model")
                return

        requests = []
        for skill_config in config['skills']:
            if 'repoUrl' not in skill_config or 'skillPath' not in skill_config:
                click.echo("✗ Each skill must have 'repoUrl' and 'skillPath'", err=True)
                return

            request = {
                'repoUrl': skill_config['repoUrl'],
                'skillPath': skill_config['skillPath'],
                'model': model,
                'options': skill_config.get('options') or {}  # Handle None options
            }
            requests.append(request)

        click.echo(f"Downloading {len(requests)} skills...")
        results = manager.download_multiple_skills(requests)

        success_count = sum(1 for r in results if r['success'])
        click.echo(f"✓ Successfully downloaded {success_count}/{len(results)} skills")

        for result in results:
            if not result['success']:
                click.echo(f"  ✗ {result['skillName']}: {result.get('error', 'Unknown error')}")

    except json.JSONDecodeError:
        click.echo("✗ Invalid JSON in configuration file", err=True)
    except Exception as e:
        click.echo(f"✗ {e}", err=True)


@cli.command('explore')
@click.argument('repo_url')
@click.option('--branch', default='main', help='Branch to explore (default: main)')
def explore(repo_url, branch):
    """Explore a repository to list available skills."""
    manager = SkillManager()

    try:
        click.echo(f"Exploring repository: {repo_url}")
        skills = manager.list_repository_skills(repo_url, branch)

        if skills:
            click.echo(f"Available skills in {repo_url}:")
            for skill in skills:
                click.echo(f"  - {skill}")
        else:
            click.echo("No skills found in repository")

    except Exception as e:
        click.echo(f"✗ {e}", err=True)


def main():
    """Entry point for the CLI."""
    cli()
