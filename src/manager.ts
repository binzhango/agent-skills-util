/**
 * Core skill management functionality
 */

import * as fs from 'fs-extra';
import * as path from 'path';
import axios from 'axios';
import { ModelType, SkillManagerOptions, SkillInfo, ModelDirectories, SelectiveDownloadOptions, SkillDownloadRequest, DownloadResult, RepositoryInfo } from './skill-types';
import { GitHandler, ValidationError } from './git-handler';
import { DependencyManager } from './dependency-manager';

export class SkillManager {
  private projectRoot: string;
  private gitHandler: GitHandler;
  private dependencyManager: DependencyManager;
  
  // Model-specific skill directory mappings
  private static readonly MODEL_DIRECTORIES: ModelDirectories = {
    'github-copilot': '.github/skills',
    'claude': '.claude/skills',
    'antigravity': '.agent/skills',
    'codex': '.codex/skills',
    'cursor': '.cursor/skills',
    'codeium': '.codeium/skills',
    'tabnine': '.tabnine/skills',
    'kite': '.kite/skills'
  };

  constructor(options: SkillManagerOptions = {}) {
    this.projectRoot = path.resolve(options.projectRoot || process.cwd());
    this.gitHandler = new GitHandler();
    this.dependencyManager = new DependencyManager();
  }

  /**
   * Auto-detect which AI model is being used in the project
   */
  async detectModel(): Promise<ModelType | null> {
    const detectionFiles: Record<ModelType, string[]> = {
      'github-copilot': ['.github/copilot.yml', '.github/workflows'],
      'claude': ['.claude', 'claude.json'],
      'antigravity': ['.agent', 'agent.json'],
      'codex': ['.codex', 'codex.json'],
      'cursor': ['.cursor', 'cursor.json'],
      'codeium': ['.codeium', 'codeium.json'],
      'tabnine': ['.tabnine', 'tabnine.json'],
      'kite': ['.kite', 'kite.json']
    };

    for (const [model, files] of Object.entries(detectionFiles)) {
      for (const filePath of files) {
        const fullPath = path.join(this.projectRoot, filePath);
        if (await fs.pathExists(fullPath)) {
          return model as ModelType;
        }
      }
    }

    return null;
  }

  /**
   * Get the skill directory path for a specific model
   */
  getSkillDirectory(model: ModelType): string {
    if (!(model in SkillManager.MODEL_DIRECTORIES)) {
      throw new Error(`Unsupported model: ${model}`);
    }

    const skillDir = path.join(this.projectRoot, SkillManager.MODEL_DIRECTORIES[model]);
    return skillDir;
  }

  /**
   * Ensure skill directory exists
   */
  private async ensureSkillDirectory(model: ModelType): Promise<string> {
    const skillDir = this.getSkillDirectory(model);
    await fs.ensureDir(skillDir);
    return skillDir;
  }

  /**
   * Download a skill from a URL
   */
  async downloadSkillFromUrl(url: string, model: ModelType, skillName?: string): Promise<void> {
    try {
      const response = await axios.get(url, { timeout: 30000 });
      
      // Determine skill name from URL if not provided
      if (!skillName) {
        const urlPath = new URL(url).pathname;
        skillName = path.basename(urlPath) || 'downloaded_skill';
      }

      // Ensure proper file extension
      if (!skillName.match(/\.(py|js|md|json|yml|yaml)$/)) {
        const contentType = response.headers['content-type'] || '';
        if (contentType.includes('python') || url.endsWith('.py')) {
          skillName += '.py';
        } else if (contentType.includes('javascript') || url.endsWith('.js')) {
          skillName += '.js';
        } else if (contentType.includes('json') || url.endsWith('.json')) {
          skillName += '.json';
        } else {
          skillName += '.md'; // Default to markdown
        }
      }

      const skillDir = await this.ensureSkillDirectory(model);
      const skillPath = path.join(skillDir, skillName);

      await fs.writeFile(skillPath, response.data, 'utf-8');
    } catch (error) {
      throw new Error(`Failed to download skill from ${url}: ${error}`);
    }
  }

  /**
   * Download a skill from a GitHub repository
   */
  async downloadGithubSkill(repo: string, filePath: string, model: ModelType, skillName?: string): Promise<void> {
    // Convert GitHub repo URL to raw content URL
    if (repo.startsWith('https://github.com/')) {
      repo = repo.replace('https://github.com/', '');
    }

    let rawUrl = `https://raw.githubusercontent.com/${repo}/main/${filePath}`;
    
    // Try main branch first, then master
    try {
      await this.downloadSkillFromUrl(rawUrl, model, skillName);
    } catch {
      rawUrl = `https://raw.githubusercontent.com/${repo}/master/${filePath}`;
      await this.downloadSkillFromUrl(rawUrl, model, skillName);
    }
  }

  /**
   * List all skills for a specific model
   */
  async listSkills(model: ModelType): Promise<string[]> {
    const skillDir = this.getSkillDirectory(model);
    
    if (!(await fs.pathExists(skillDir))) {
      return [];
    }

    const files = await fs.readdir(skillDir);
    return files
      .filter(file => !file.startsWith('.'))
      .sort();
  }

  /**
   * Get detailed information about skills
   */
  async getSkillsInfo(model: ModelType): Promise<SkillInfo[]> {
    const skillDir = this.getSkillDirectory(model);
    
    if (!(await fs.pathExists(skillDir))) {
      return [];
    }

    const files = await fs.readdir(skillDir);
    const skillsInfo: SkillInfo[] = [];

    for (const file of files) {
      if (!file.startsWith('.')) {
        const filePath = path.join(skillDir, file);
        const stats = await fs.stat(filePath);
        
        skillsInfo.push({
          name: file,
          path: filePath,
          model,
          size: stats.size,
          modified: stats.mtime
        });
      }
    }

    return skillsInfo.sort((a, b) => a.name.localeCompare(b.name));
  }

  /**
   * Remove a skill from the specified model directory
   */
  async removeSkill(model: ModelType, skillName: string): Promise<boolean> {
    const skillDir = this.getSkillDirectory(model);
    const skillPath = path.join(skillDir, skillName);

    if (await fs.pathExists(skillPath)) {
      await fs.remove(skillPath);
      return true;
    }
    
    return false;
  }

  /**
   * Copy a skill from one model directory to another
   */
  async copySkill(sourceModel: ModelType, targetModel: ModelType, skillName: string): Promise<boolean> {
    const sourceDir = this.getSkillDirectory(sourceModel);
    const targetDir = await this.ensureSkillDirectory(targetModel);
    
    const sourcePath = path.join(sourceDir, skillName);
    const targetPath = path.join(targetDir, skillName);

    if (!(await fs.pathExists(sourcePath))) {
      return false;
    }

    await fs.copy(sourcePath, targetPath);
    return true;
  }

  /**
   * Get list of supported AI models
   */
  getSupportedModels(): ModelType[] {
    return Object.keys(SkillManager.MODEL_DIRECTORIES) as ModelType[];
  }

  /**
   * Download a specific skill from a repository using sparse-checkout
   */
  async downloadSkillSelective(
    repoUrl: string,
    skillPath: string,
    model: ModelType,
    options: SelectiveDownloadOptions = {}
  ): Promise<DownloadResult> {
    try {
      // Validate inputs
      if (!(model in SkillManager.MODEL_DIRECTORIES)) {
        throw new ValidationError(`Unsupported model: ${model}`);
      }

      // Initialize git handler if needed
      await this.gitHandler.initialize();

      // Get skill directory
      const skillDir = await this.ensureSkillDirectory(model);

      // Determine skill name
      const skillName = options.skillName || path.basename(skillPath) || 'downloaded_skill';

      // Create target directory for this skill
      const targetDir = path.join(skillDir, skillName);

      // Download using git handler
      const downloadedFiles = await this.gitHandler.cloneWithSparseCheckout(
        repoUrl,
        skillPath,
        targetDir,
        options
      );

      // Install dependencies if requested
      let installedDependencies: string[] = [];
      if (options.installDependencies) {
        try {
          const packageManager = options.dependencyManager === 'auto' ? undefined : 
            (options.dependencyManager as 'npm' | 'yarn' | 'pnpm');
          
          const result = await this.dependencyManager.installDependencies(targetDir, packageManager);
          if (result.success) {
            installedDependencies = result.installedDependencies;
          } else if (result.error) {
            // Log warning but don't fail the download
            console.warn(`Warning: Dependency installation failed: ${result.error}`);
          }
        } catch (error) {
          console.warn(`Warning: Dependency installation failed: ${error}`);
        }
      }

      return {
        success: true,
        skillName,
        model,
        downloadedFiles,
        installedDependencies
      };

    } catch (error) {
      return {
        success: false,
        skillName: options.skillName || path.basename(skillPath) || 'unknown',
        model,
        error: error instanceof Error ? error.message : String(error),
        downloadedFiles: [],
        installedDependencies: []
      };
    }
  }

  /**
   * Download multiple skills in batch
   */
  async downloadMultipleSkills(requests: SkillDownloadRequest[]): Promise<DownloadResult[]> {
    const results: DownloadResult[] = [];

    // Group requests by repository for efficiency (Requirement 7.2)
    const repoGroups: { [repoUrl: string]: SkillDownloadRequest[] } = {};
    for (const request of requests) {
      if (!repoGroups[request.repoUrl]) {
        repoGroups[request.repoUrl] = [];
      }
      repoGroups[request.repoUrl].push(request);
    }

    // Process each repository group
    for (const [, repoRequests] of Object.entries(repoGroups)) {
      for (const request of repoRequests) {
        const result = await this.downloadSkillSelective(
          request.repoUrl,
          request.skillPath,
          request.model,
          request.options
        );
        results.push(result);
      }
    }

    return results;
  }

  /**
   * List available skills in a repository
   */
  async listRepositorySkills(repoUrl: string): Promise<string[]> {
    await this.gitHandler.initialize();
    return this.gitHandler.listRepositorySkills(repoUrl);
  }

  /**
   * Get information about a repository
   */
  async getRepositoryInfo(repoUrl: string): Promise<RepositoryInfo> {
    await this.gitHandler.initialize();
    return this.gitHandler.getRepositoryInfo(repoUrl);
  }
}