/**
 * Git Handler for selective skill download operations
 */

import * as fs from 'fs-extra';
import * as path from 'path';
import * as os from 'os';
import { GitUtils } from './git-utils';
import { 
  RepositoryInfo, 
  SelectiveDownloadOptions
} from './skill-types';

export class GitError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'GitError';
  }
}

export class ValidationError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ValidationError';
  }
}

export class NetworkError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'NetworkError';
  }
}

export class GitHandler {
  private timeout: number;
  private retryAttempts: number;

  constructor(timeout: number = 300, retryAttempts: number = 3) {
    this.timeout = timeout;
    this.retryAttempts = retryAttempts;
  }

  /**
   * Initialize the GitHandler and verify git availability
   */
  async initialize(): Promise<void> {
    if (!(await GitUtils.isGitAvailable())) {
      throw new GitError(GitUtils.getGitInstallationGuidance());
    }

    if (!(await GitUtils.isGitVersionSupported())) {
      const version = await GitUtils.getGitVersion();
      if (version) {
        throw new GitError(GitUtils.getVersionUpgradeGuidance(version));
      } else {
        throw new GitError('Unable to determine git version');
      }
    }
  }

  /**
   * Validate if a URL is a valid git repository
   */
  async isValidRepository(url: string): Promise<boolean> {
    if (!GitUtils.isValidRepositoryUrl(url)) {
      return false;
    }

    // Additional validation by attempting to get repository info
    try {
      const result = await GitUtils.executeGitCommand(['ls-remote', '--heads', url], {
        timeout: 30000
      });
      return result.success;
    } catch {
      return false;
    }
  }

  /**
   * Get information about a git repository
   */
  async getRepositoryInfo(url: string): Promise<RepositoryInfo> {
    if (!(await this.isValidRepository(url))) {
      throw new ValidationError(`Invalid repository URL: ${url}`);
    }

    try {
      // Get remote branches to determine default branch
      const result = await GitUtils.executeGitCommand(['ls-remote', '--heads', url], {
        timeout: this.timeout * 1000
      });

      if (!result.success) {
        throw new GitError(`Failed to access repository: ${result.stderr}`);
      }

      // Parse branches from output
      const branches: string[] = [];
      for (const line of result.stdout.split('\n')) {
        if (line.trim()) {
          const parts = line.split('\t');
          if (parts.length >= 2) {
            const branchRef = parts[1];
            if (branchRef.startsWith('refs/heads/')) {
              const branchName = branchRef.replace('refs/heads/', '');
              branches.push(branchName);
            }
          }
        }
      }

      // Determine default branch (prefer main, then master, then first available)
      let defaultBranch = 'main';
      if (!branches.includes('main')) {
        if (branches.includes('master')) {
          defaultBranch = 'master';
        } else if (branches.length > 0) {
          defaultBranch = branches[0];
        }
      }

      // For now, we'll return basic info - skill detection would require cloning
      return {
        url,
        defaultBranch,
        availableSkills: [], // Would need full clone to detect
        lastUpdated: new Date(),
        size: 0 // Would need additional API calls to determine
      };
    } catch (error) {
      if (error instanceof GitError || error instanceof ValidationError) {
        throw error;
      }
      throw new GitError(`Failed to get repository information: ${error}`);
    }
  }

  /**
   * Initialize sparse-checkout in a git repository
   */
  async initializeSparseCheckout(repoPath: string): Promise<void> {
    try {
      // Enable sparse-checkout
      let result = await GitUtils.executeGitCommand(
        ['config', 'core.sparseCheckout', 'true'],
        { cwd: repoPath, timeout: this.timeout * 1000 }
      );

      if (!result.success) {
        throw new GitError(`Failed to enable sparse-checkout: ${result.stderr}`);
      }

      // Initialize sparse-checkout
      result = await GitUtils.executeGitCommand(
        ['sparse-checkout', 'init'],
        { cwd: repoPath, timeout: this.timeout * 1000 }
      );

      if (!result.success) {
        throw new GitError(`Failed to initialize sparse-checkout: ${result.stderr}`);
      }
    } catch (error) {
      if (error instanceof GitError) {
        throw error;
      }
      throw new GitError(`Failed to initialize sparse-checkout: ${error}`);
    }
  }

  /**
   * Configure sparse-checkout patterns for specific skill paths
   */
  async configureSparseCheckout(repoPath: string, skillPaths: string[]): Promise<void> {
    try {
      // Set sparse-checkout patterns
      const result = await GitUtils.executeGitCommand(
        ['sparse-checkout', 'set', ...skillPaths],
        { cwd: repoPath, timeout: this.timeout * 1000 }
      );

      if (!result.success) {
        throw new GitError(`Failed to configure sparse-checkout: ${result.stderr}`);
      }
    } catch (error) {
      if (error instanceof GitError) {
        throw error;
      }
      throw new GitError(`Failed to configure sparse-checkout: ${error}`);
    }
  }

  /**
   * Clone a repository with sparse-checkout for a specific skill
   */
  async cloneWithSparseCheckout(
    repoUrl: string,
    skillPath: string,
    targetDir: string,
    options: SelectiveDownloadOptions = {}
  ): Promise<string[]> {
    if (!(await this.isValidRepository(repoUrl))) {
      throw new ValidationError(`Invalid repository URL: ${repoUrl}`);
    }

    if (!skillPath || skillPath.startsWith('/') || skillPath.includes('..')) {
      throw new ValidationError(`Invalid skill path: ${skillPath}`);
    }

    const defaultOptions: Required<SelectiveDownloadOptions> = {
      skillName: options.skillName || '',
      useShallowClone: options.useShallowClone ?? true,
      installDependencies: options.installDependencies ?? true,
      dependencyManager: options.dependencyManager || 'auto',
      timeout: options.timeout || this.timeout,
      retryAttempts: options.retryAttempts || this.retryAttempts
    };

    await fs.ensureDir(targetDir);

    // Create temporary directory for git operations
    const tempDir = await fs.mkdtemp(path.join(os.tmpdir(), 'git-handler-'));
    const tempRepoPath = path.join(tempDir, 'repo');

    try {
      // Initialize empty repository
      let result = await GitUtils.executeGitCommand(['init'], {
        cwd: tempDir,
        timeout: defaultOptions.timeout * 1000
      });

      if (!result.success) {
        throw new GitError(`Failed to initialize repository: ${result.stderr}`);
      }

      // Create the repo directory
      await fs.ensureDir(tempRepoPath);

      // Add remote origin
      result = await GitUtils.executeGitCommand(
        ['remote', 'add', 'origin', repoUrl],
        { cwd: tempRepoPath, timeout: defaultOptions.timeout * 1000 }
      );

      if (!result.success) {
        throw new GitError(`Failed to add remote origin: ${result.stderr}`);
      }

      // Initialize and configure sparse-checkout
      await this.initializeSparseCheckout(tempRepoPath);
      await this.configureSparseCheckout(tempRepoPath, [skillPath]);

      // Perform shallow clone with sparse-checkout
      const repoInfo = await this.getRepositoryInfo(repoUrl);
      const cloneArgs = ['pull', 'origin', repoInfo.defaultBranch];

      if (defaultOptions.useShallowClone) {
        cloneArgs.push('--depth', '1');
      }

      // Retry logic for network operations
      let lastError: string | null = null;
      for (let attempt = 0; attempt < defaultOptions.retryAttempts; attempt++) {
        try {
          result = await GitUtils.executeGitCommand(cloneArgs, {
            cwd: tempRepoPath,
            timeout: defaultOptions.timeout * 1000
          });

          if (result.success) {
            break;
          } else {
            lastError = result.stderr;
          }
        } catch (error) {
          lastError = String(error);
        }

        if (attempt < defaultOptions.retryAttempts - 1) {
          // Exponential backoff
          await this.sleep(Math.pow(2, attempt) * 1000);
        }
      }

      if (!result || !result.success) {
        throw new NetworkError(
          `Failed to clone repository after ${defaultOptions.retryAttempts} attempts: ${lastError}`
        );
      }

      // Verify skill path exists
      const skillSourcePath = path.join(tempRepoPath, skillPath);
      if (!(await fs.pathExists(skillSourcePath))) {
        throw new ValidationError(`Skill path '${skillPath}' not found in repository`);
      }

      // Copy skill files to target directory
      const downloadedFiles: string[] = [];
      const stats = await fs.stat(skillSourcePath);

      if (stats.isFile()) {
        // Single file skill
        const targetFile = path.join(targetDir, path.basename(skillSourcePath));
        await fs.copy(skillSourcePath, targetFile);
        downloadedFiles.push(path.relative(targetDir, targetFile));
      } else {
        // Directory skill - copy entire subtree
        await this.copyDirectoryRecursively(skillSourcePath, targetDir, downloadedFiles, targetDir);
      }

      return downloadedFiles;
    } catch (error) {
      if (error instanceof GitError || error instanceof ValidationError || error instanceof NetworkError) {
        throw error;
      }
      throw new GitError(`Unexpected error during clone operation: ${error}`);
    } finally {
      // Clean up temporary directory
      try {
        await fs.remove(tempDir);
      } catch {
        // Ignore cleanup errors
      }
    }
  }

  /**
   * List available skills in a repository
   */
  async listRepositorySkills(repoUrl: string): Promise<string[]> {
    if (!(await this.isValidRepository(repoUrl))) {
      throw new ValidationError(`Invalid repository URL: ${repoUrl}`);
    }

    // For now, return empty list - full implementation would require
    // cloning the repository and scanning for skill directories
    // This is a placeholder for future enhancement
    return [];
  }

  /**
   * Check if git is available on the system
   */
  async isGitAvailable(): Promise<boolean> {
    return (await GitUtils.isGitAvailable()) && (await GitUtils.isGitVersionSupported());
  }

  /**
   * Get the git version string
   */
  async getGitVersion(): Promise<string | null> {
    const version = await GitUtils.getGitVersion();
    return version?.full || null;
  }

  /**
   * Helper method to copy directory recursively and track files
   */
  private async copyDirectoryRecursively(
    sourcePath: string,
    targetPath: string,
    downloadedFiles: string[],
    baseTargetDir: string
  ): Promise<void> {
    const items = await fs.readdir(sourcePath);

    for (const item of items) {
      const sourceItemPath = path.join(sourcePath, item);
      const targetItemPath = path.join(targetPath, item);
      const stats = await fs.stat(sourceItemPath);

      if (stats.isDirectory()) {
        await fs.ensureDir(targetItemPath);
        await this.copyDirectoryRecursively(sourceItemPath, targetItemPath, downloadedFiles, baseTargetDir);
      } else {
        await fs.copy(sourceItemPath, targetItemPath);
        downloadedFiles.push(path.relative(baseTargetDir, targetItemPath));
      }
    }
  }

  /**
   * Helper method for async sleep
   */
  private sleep(ms: number): Promise<void> {
    return new Promise(resolve => setTimeout(resolve, ms));
  }
}