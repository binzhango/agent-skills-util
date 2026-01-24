/**
 * Dependency management for AI skills
 */

import * as fs from 'fs-extra';
import * as path from 'path';
import { spawn, SpawnOptions } from 'child_process';
import { DependencyFile } from './skill-types';

export interface PackageManagerInfo {
  available: boolean;
  version?: string;
}

export interface DependencyManagerInfo {
  npm: PackageManagerInfo;
  yarn: PackageManagerInfo;
  pnpm: PackageManagerInfo;
  nodeVersion?: string;
}

export interface DependencyInstallResult {
  success: boolean;
  installedDependencies: string[];
  error?: string;
}

export class DependencyError extends Error {
  constructor(message: string, public readonly cause?: Error) {
    super(message);
    this.name = 'DependencyError';
  }
}

export class DependencyManager {
  private installTimeout: number;
  private preferredManager: 'npm' | 'yarn' | 'pnpm' | 'auto';

  constructor(options: {
    installTimeout?: number;
    preferredManager?: 'npm' | 'yarn' | 'pnpm' | 'auto';
  } = {}) {
    this.installTimeout = options.installTimeout || 600000; // 10 minutes default
    this.preferredManager = options.preferredManager || 'auto';
  }

  /**
   * Check if npm is available
   */
  async isNpmAvailable(): Promise<boolean> {
    try {
      const result = await this.executeCommand('npm', ['--version'], { timeout: 10000 });
      return result.exitCode === 0;
    } catch {
      return false;
    }
  }

  /**
   * Check if yarn is available
   */
  async isYarnAvailable(): Promise<boolean> {
    try {
      const result = await this.executeCommand('yarn', ['--version'], { timeout: 10000 });
      return result.exitCode === 0;
    } catch {
      return false;
    }
  }

  /**
   * Check if pnpm is available
   */
  async isPnpmAvailable(): Promise<boolean> {
    try {
      const result = await this.executeCommand('pnpm', ['--version'], { timeout: 10000 });
      return result.exitCode === 0;
    } catch {
      return false;
    }
  }

  /**
   * Detect dependency files in a skill directory
   */
  async detectDependencyFiles(skillPath: string): Promise<DependencyFile[]> {
    const skillDir = path.resolve(skillPath);
    const dependencyFiles: DependencyFile[] = [];

    // Check for package.json
    const packageJsonPath = path.join(skillDir, 'package.json');
    if (await fs.pathExists(packageJsonPath)) {
      try {
        const content = await fs.readFile(packageJsonPath, 'utf-8');
        dependencyFiles.push({
          path: packageJsonPath,
          type: 'package.json',
          content
        });
      } catch (error) {
        console.warn(`Failed to read package.json: ${error}`);
      }
    }

    return dependencyFiles;
  }

  /**
   * Resolve dependencies from dependency files
   */
  async resolveDependencies(files: DependencyFile[]): Promise<string[]> {
    const dependencies: string[] = [];

    for (const depFile of files) {
      if (depFile.type === 'package.json') {
        try {
          const packageJson = JSON.parse(depFile.content);
          
          // Extract dependencies
          if (packageJson.dependencies) {
            dependencies.push(...Object.keys(packageJson.dependencies));
          }
          
          // Extract devDependencies
          if (packageJson.devDependencies) {
            dependencies.push(...Object.keys(packageJson.devDependencies));
          }
          
          // Extract peerDependencies
          if (packageJson.peerDependencies) {
            dependencies.push(...Object.keys(packageJson.peerDependencies));
          }
          
        } catch (error) {
          console.warn(`Failed to parse package.json: ${error}`);
        }
      }
    }

    return [...new Set(dependencies)]; // Remove duplicates
  }

  /**
   * Determine the best package manager to use
   */
  private async determineBestPackageManager(): Promise<'npm' | 'yarn' | 'pnpm' | null> {
    if (this.preferredManager !== 'auto') {
      // Check if preferred manager is available
      const isAvailable = await this.isPackageManagerAvailable(this.preferredManager);
      if (isAvailable) {
        return this.preferredManager;
      }
    }

    // Auto-detect best available package manager
    if (await this.isPnpmAvailable()) {
      return 'pnpm';
    }
    if (await this.isYarnAvailable()) {
      return 'yarn';
    }
    if (await this.isNpmAvailable()) {
      return 'npm';
    }

    return null;
  }

  /**
   * Check if a specific package manager is available
   */
  private async isPackageManagerAvailable(manager: 'npm' | 'yarn' | 'pnpm'): Promise<boolean> {
    switch (manager) {
      case 'npm':
        return this.isNpmAvailable();
      case 'yarn':
        return this.isYarnAvailable();
      case 'pnpm':
        return this.isPnpmAvailable();
      default:
        return false;
    }
  }

  /**
   * Get install command for a package manager
   */
  private getInstallCommand(manager: 'npm' | 'yarn' | 'pnpm'): string[] {
    switch (manager) {
      case 'npm':
        return ['npm', 'install'];
      case 'yarn':
        return ['yarn', 'install'];
      case 'pnpm':
        return ['pnpm', 'install'];
      default:
        throw new DependencyError(`Unsupported package manager: ${manager}`);
    }
  }

  /**
   * Install dependencies for a skill
   */
  async installDependencies(skillPath: string, packageManager?: 'npm' | 'yarn' | 'pnpm'): Promise<DependencyInstallResult> {
    try {
      // Detect dependency files
      const dependencyFiles = await this.detectDependencyFiles(skillPath);
      if (dependencyFiles.length === 0) {
        return {
          success: true,
          installedDependencies: []
        };
      }

      // Determine package manager to use
      const manager = packageManager || await this.determineBestPackageManager();
      if (!manager) {
        return {
          success: false,
          installedDependencies: [],
          error: 'No package manager available (npm, yarn, or pnpm)'
        };
      }

      // Check if package manager is actually available
      const isAvailable = await this.isPackageManagerAvailable(manager);
      if (!isAvailable) {
        return {
          success: false,
          installedDependencies: [],
          error: `Requested package manager '${manager}' is not available`
        };
      }

      // Resolve dependencies
      const dependencies = await this.resolveDependencies(dependencyFiles);
      if (dependencies.length === 0) {
        return {
          success: true,
          installedDependencies: []
        };
      }

      // Install dependencies
      const installCmd = this.getInstallCommand(manager);
      console.log(`Installing dependencies with command: ${installCmd.join(' ')}`);

      const result = await this.executeCommand(
        installCmd[0],
        installCmd.slice(1),
        {
          cwd: skillPath,
          timeout: this.installTimeout
        }
      );

      if (result.exitCode === 0) {
        return {
          success: true,
          installedDependencies: dependencies
        };
      } else {
        return {
          success: false,
          installedDependencies: [],
          error: `Dependency installation failed: ${result.stderr}`
        };
      }

    } catch (error) {
      return {
        success: false,
        installedDependencies: [],
        error: `Dependency installation failed: ${error instanceof Error ? error.message : String(error)}`
      };
    }
  }

  /**
   * Get information about available package managers
   */
  async getPackageManagerInfo(): Promise<DependencyManagerInfo> {
    const info: DependencyManagerInfo = {
      npm: { available: false },
      yarn: { available: false },
      pnpm: { available: false }
    };

    // Check npm
    if (await this.isNpmAvailable()) {
      try {
        const result = await this.executeCommand('npm', ['--version'], { timeout: 10000 });
        if (result.exitCode === 0) {
          info.npm = {
            available: true,
            version: result.stdout.trim()
          };
        }
      } catch {
        info.npm = { available: false };
      }
    }

    // Check yarn
    if (await this.isYarnAvailable()) {
      try {
        const result = await this.executeCommand('yarn', ['--version'], { timeout: 10000 });
        if (result.exitCode === 0) {
          info.yarn = {
            available: true,
            version: result.stdout.trim()
          };
        }
      } catch {
        info.yarn = { available: false };
      }
    }

    // Check pnpm
    if (await this.isPnpmAvailable()) {
      try {
        const result = await this.executeCommand('pnpm', ['--version'], { timeout: 10000 });
        if (result.exitCode === 0) {
          info.pnpm = {
            available: true,
            version: result.stdout.trim()
          };
        }
      } catch {
        info.pnpm = { available: false };
      }
    }

    // Get Node.js version
    try {
      const result = await this.executeCommand('node', ['--version'], { timeout: 10000 });
      if (result.exitCode === 0) {
        info.nodeVersion = result.stdout.trim();
      }
    } catch {
      // Node version not available
    }

    return info;
  }

  /**
   * Execute a command with timeout support
   */
  private executeCommand(
    command: string,
    args: string[],
    options: SpawnOptions & { timeout?: number } = {}
  ): Promise<{ exitCode: number; stdout: string; stderr: string }> {
    return new Promise((resolve, reject) => {
      const { timeout = 30000, ...spawnOptions } = options;
      
      const child = spawn(command, args, {
        stdio: 'pipe',
        ...spawnOptions
      });

      let stdout = '';
      let stderr = '';
      let timeoutId: NodeJS.Timeout | null = null;

      if (child.stdout) {
        child.stdout.on('data', (data) => {
          stdout += data.toString();
        });
      }

      if (child.stderr) {
        child.stderr.on('data', (data) => {
          stderr += data.toString();
        });
      }

      child.on('close', (code) => {
        if (timeoutId) {
          clearTimeout(timeoutId);
        }
        resolve({
          exitCode: code || 0,
          stdout: stdout.trim(),
          stderr: stderr.trim()
        });
      });

      child.on('error', (error) => {
        if (timeoutId) {
          clearTimeout(timeoutId);
        }
        reject(new DependencyError(`Command execution failed: ${error.message}`, error));
      });

      // Set timeout
      if (timeout > 0) {
        timeoutId = setTimeout(() => {
          child.kill('SIGTERM');
          reject(new DependencyError(`Command timed out after ${timeout}ms`));
        }, timeout);
      }
    });
  }
}