/**
 * Git command execution utilities for TypeScript
 */

import { spawn, SpawnOptions } from 'child_process';
import { GitCommandResult, GitVersion } from './skill-types';

export class GitUtils {
  private static readonly MIN_GIT_VERSION = { major: 2, minor: 25, patch: 0 };

  /**
   * Execute a git command and return the result
   */
  static async executeGitCommand(
    args: string[],
    options: SpawnOptions = {}
  ): Promise<GitCommandResult> {
    return new Promise((resolve) => {
      const gitProcess = spawn('git', args, {
        stdio: ['pipe', 'pipe', 'pipe'],
        ...options
      });

      let stdout = '';
      let stderr = '';

      gitProcess.stdout?.on('data', (data) => {
        stdout += data.toString();
      });

      gitProcess.stderr?.on('data', (data) => {
        stderr += data.toString();
      });

      gitProcess.on('close', (exitCode) => {
        resolve({
          success: exitCode === 0,
          stdout: stdout.trim(),
          stderr: stderr.trim(),
          exitCode: exitCode || 0
        });
      });

      gitProcess.on('error', (error) => {
        resolve({
          success: false,
          stdout: '',
          stderr: error.message,
          exitCode: 1
        });
      });
    });
  }

  /**
   * Check if git is available on the system
   */
  static async isGitAvailable(): Promise<boolean> {
    try {
      const result = await this.executeGitCommand(['--version']);
      return result.success;
    } catch {
      return false;
    }
  }

  /**
   * Get the installed git version
   */
  static async getGitVersion(): Promise<GitVersion | null> {
    try {
      const result = await this.executeGitCommand(['--version']);
      
      if (!result.success) {
        return null;
      }

      // Parse version from output like "git version 2.34.1"
      const versionMatch = result.stdout.match(/git version (\d+)\.(\d+)\.(\d+)/);
      
      if (!versionMatch) {
        return null;
      }

      const major = parseInt(versionMatch[1], 10);
      const minor = parseInt(versionMatch[2], 10);
      const patch = parseInt(versionMatch[3], 10);

      return {
        major,
        minor,
        patch,
        full: result.stdout
      };
    } catch {
      return null;
    }
  }

  /**
   * Check if the installed git version supports sparse-checkout
   */
  static async isGitVersionSupported(): Promise<boolean> {
    const version = await this.getGitVersion();
    
    if (!version) {
      return false;
    }

    const { major, minor, patch } = version;
    const minVersion = this.MIN_GIT_VERSION;

    if (major > minVersion.major) {
      return true;
    }

    if (major === minVersion.major && minor > minVersion.minor) {
      return true;
    }

    if (major === minVersion.major && minor === minVersion.minor && patch >= minVersion.patch) {
      return true;
    }

    return false;
  }

  /**
   * Validate a git repository URL
   */
  static isValidRepositoryUrl(url: string): boolean {
    // Check for common git URL patterns
    const patterns = [
      /^https:\/\/github\.com\/[\w\-.]+\/[\w\-.]+(?:\.git)?$/,
      /^git@github\.com:[\w\-.]+\/[\w\-.]+(?:\.git)?$/,
      /^https:\/\/gitlab\.com\/[\w\-.]+\/[\w\-.]+(?:\.git)?$/,
      /^git@gitlab\.com:[\w\-.]+\/[\w\-.]+(?:\.git)?$/,
      /^https:\/\/bitbucket\.org\/[\w\-.]+\/[\w\-.]+(?:\.git)?$/,
      /^git@bitbucket\.org:[\w\-.]+\/[\w\-.]+(?:\.git)?$/,
      // Generic git URL patterns
      /^https:\/\/[\w\-.]+\/[\w\-./]+(?:\.git)?$/,
      /^git@[\w\-.]+:[\w\-./]+(?:\.git)?$/
    ];

    return patterns.some(pattern => pattern.test(url));
  }

  /**
   * Get installation guidance message for git
   */
  static getGitInstallationGuidance(): string {
    const platform = process.platform;
    
    switch (platform) {
      case 'darwin':
        return 'Install git using Homebrew: brew install git\nOr download from: https://git-scm.com/download/mac';
      case 'win32':
        return 'Download Git for Windows from: https://git-scm.com/download/win';
      case 'linux':
        return 'Install git using your package manager:\n' +
               '  Ubuntu/Debian: sudo apt-get install git\n' +
               '  CentOS/RHEL: sudo yum install git\n' +
               '  Fedora: sudo dnf install git';
      default:
        return 'Install git from: https://git-scm.com/downloads';
    }
  }

  /**
   * Get version upgrade guidance message
   */
  static getVersionUpgradeGuidance(currentVersion: GitVersion): string {
    return `Git version ${currentVersion.full} detected.\n` +
           `Sparse-checkout requires git >= ${this.MIN_GIT_VERSION.major}.${this.MIN_GIT_VERSION.minor}.${this.MIN_GIT_VERSION.patch}\n` +
           'Please upgrade git to use selective skill download functionality.\n' +
           this.getGitInstallationGuidance();
  }
}