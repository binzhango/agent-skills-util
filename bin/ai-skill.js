#!/usr/bin/env node

const { program } = require('commander');
const { SkillManager } = require('../lib/manager');
const fs = require('fs');
const path = require('path');

const manager = new SkillManager();

program
  .name('ai-skill')
  .description('AI Skill Manager - Manage skills for different AI coding assistants')
  .version('1.0.0');

program
  .command('download <url>')
  .description('Download a skill from a URL')
  .option('-m, --model <model>', 'Target AI model (auto-detected if not specified)')
  .option('-n, --name <name>', 'Custom name for the skill')
  .action(async (url, options) => {
    try {
      let model = options.model;
      
      if (!model) {
        model = await manager.detectModel();
        if (model) {
          console.log(`Auto-detected model: ${model}`);
        } else {
          console.error('Could not auto-detect model. Please specify with --model');
          process.exit(1);
        }
      }

      await manager.downloadSkillFromUrl(url, model, options.name);
      console.log(`✓ Downloaded skill to ${model}`);
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('github <repo> <path>')
  .description('Download skill from GitHub repository')
  .option('-m, --model <model>', 'Target AI model (auto-detected if not specified)')
  .option('-n, --name <name>', 'Custom name for the skill')
  .action(async (repo, path, options) => {
    try {
      let model = options.model;
      
      if (!model) {
        model = await manager.detectModel();
        if (model) {
          console.log(`Auto-detected model: ${model}`);
        } else {
          console.error('Could not auto-detect model. Please specify with --model');
          process.exit(1);
        }
      }

      await manager.downloadGithubSkill(repo, path, model, options.name);
      console.log(`✓ Downloaded skill from GitHub to ${model}`);
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('list')
  .description('List skills')
  .option('-m, --model <model>', 'Target AI model (auto-detected if not specified)')
  .option('-a, --all', 'List skills for all models')
  .action(async (options) => {
    try {
      if (options.all) {
        const models = manager.getSupportedModels();
        for (const model of models) {
          const skills = await manager.listSkills(model);
          if (skills.length > 0) {
            console.log(`\n${model}:`);
            skills.forEach(skill => console.log(`  - ${skill}`));
          }
        }
      } else {
        let model = options.model;
        
        if (!model) {
          model = await manager.detectModel();
          if (model) {
            console.log(`Auto-detected model: ${model}`);
          } else {
            console.error('Could not auto-detect model. Please specify with --model');
            process.exit(1);
          }
        }

        const skills = await manager.listSkills(model);
        if (skills.length > 0) {
          console.log(`Skills for ${model}:`);
          skills.forEach(skill => console.log(`  - ${skill}`));
        } else {
          console.log(`No skills found for ${model}`);
        }
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('remove <skillName>')
  .description('Remove a skill')
  .option('-m, --model <model>', 'Target AI model (auto-detected if not specified)')
  .action(async (skillName, options) => {
    try {
      let model = options.model;
      
      if (!model) {
        model = await manager.detectModel();
        if (model) {
          console.log(`Auto-detected model: ${model}`);
        } else {
          console.error('Could not auto-detect model. Please specify with --model');
          process.exit(1);
        }
      }

      const success = await manager.removeSkill(model, skillName);
      if (success) {
        console.log(`✓ Removed skill '${skillName}' from ${model}`);
      } else {
        console.log(`✗ Skill '${skillName}' not found in ${model}`);
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('copy <skillName>')
  .description('Copy skill between models')
  .requiredOption('--from <sourceModel>', 'Source model')
  .requiredOption('--to <targetModel>', 'Target model')
  .action(async (skillName, options) => {
    try {
      const success = await manager.copySkill(options.from, options.to, skillName);
      if (success) {
        console.log(`✓ Copied skill '${skillName}' from ${options.from} to ${options.to}`);
      } else {
        console.log(`✗ Skill '${skillName}' not found in ${options.from}`);
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('detect')
  .description('Detect which AI model is being used')
  .action(async () => {
    try {
      const detected = await manager.detectModel();
      if (detected) {
        console.log(`Detected AI model: ${detected}`);
      } else {
        console.log('No AI model detected in current project');
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('models')
  .description('List all supported AI models')
  .action(() => {
    console.log('Supported AI models:');
    const models = manager.getSupportedModels();
    models.forEach(model => console.log(`  - ${model}`));
  });

program
  .command('download-selective <repoUrl> <skillPath>')
  .description('Download a specific skill from a git repository using sparse-checkout')
  .option('-m, --model <model>', 'Target AI model (auto-detected if not specified)')
  .option('-n, --name <name>', 'Custom name for the skill')
  .option('--no-deps', 'Skip dependency installation')
  .option('--no-shallow', 'Disable shallow clone (default: enabled)')
  .option('--timeout <timeout>', 'Timeout in seconds (default: 300)', '300')
  .option('--retries <retries>', 'Number of retry attempts (default: 3)', '3')
  .action(async (repoUrl, skillPath, options) => {
    try {
      let model = options.model;
      
      if (!model) {
        model = await manager.detectModel();
        if (model) {
          console.log(`Auto-detected model: ${model}`);
        } else {
          console.error('Could not auto-detect model. Please specify with --model');
          process.exit(1);
        }
      }

      const downloadOptions = {
        skillName: options.name,
        useShallowClone: !options.noShallow,
        installDependencies: !options.noDeps,
        timeout: parseInt(options.timeout),
        retryAttempts: parseInt(options.retries)
      };

      console.log(`Downloading skill '${skillPath}' from ${repoUrl}...`);
      
      // Show progress for long-running operations
      const progressInterval = setInterval(() => {
        process.stdout.write('.');
      }, 1000);

      try {
        const result = await manager.downloadSkillSelective(repoUrl, skillPath, model, downloadOptions);
        clearInterval(progressInterval);
        console.log(''); // New line after progress dots
        
        if (result.success) {
          console.log(`✓ Downloaded skill to ${model}`);
          if (result.installedDependencies && result.installedDependencies.length > 0) {
            console.log(`  Installed ${result.installedDependencies.length} dependencies`);
          }
        } else {
          console.error(`✗ ${result.error || 'Unknown error'}`);
          process.exit(1);
        }
      } catch (error) {
        clearInterval(progressInterval);
        console.log(''); // New line after progress dots
        throw error;
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('download-batch <configFile>')
  .description('Download multiple skills from a configuration file')
  .option('-m, --model <model>', 'Target AI model (auto-detected if not specified)')
  .action(async (configFile, options) => {
    try {
      let model = options.model;
      
      if (!model) {
        model = await manager.detectModel();
        if (model) {
          console.log(`Auto-detected model: ${model}`);
        } else {
          console.error('Could not auto-detect model. Please specify with --model');
          process.exit(1);
        }
      }

      // Read and parse configuration file
      if (!fs.existsSync(configFile)) {
        console.error(`✗ Configuration file not found: ${configFile}`);
        process.exit(1);
      }

      let config;
      try {
        const configContent = fs.readFileSync(configFile, 'utf8');
        config = JSON.parse(configContent);
      } catch (error) {
        console.error('✗ Invalid JSON in configuration file');
        process.exit(1);
      }

      if (!config.skills || !Array.isArray(config.skills)) {
        console.error("✗ Configuration file must contain 'skills' array");
        process.exit(1);
      }

      // Validate skill configurations
      for (const skill of config.skills) {
        if (!skill.repoUrl || !skill.skillPath) {
          console.error("✗ Each skill must have 'repoUrl' and 'skillPath'");
          process.exit(1);
        }
      }

      // Build download requests
      const requests = config.skills.map(skill => ({
        repoUrl: skill.repoUrl,
        skillPath: skill.skillPath,
        model: model,
        options: skill.options || {}
      }));

      console.log(`Downloading ${requests.length} skills...`);
      
      // Show progress for long-running operations
      const progressInterval = setInterval(() => {
        process.stdout.write('.');
      }, 2000);

      try {
        const results = await manager.downloadMultipleSkills(requests);
        clearInterval(progressInterval);
        console.log(''); // New line after progress dots
        
        const successCount = results.filter(r => r.success).length;
        console.log(`✓ Successfully downloaded ${successCount}/${results.length} skills`);
        
        // Report failures
        results.forEach(result => {
          if (!result.success) {
            console.log(`  ✗ ${result.skillName}: ${result.error || 'Unknown error'}`);
          }
        });
      } catch (error) {
        clearInterval(progressInterval);
        console.log(''); // New line after progress dots
        throw error;
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program
  .command('explore <repoUrl>')
  .description('Explore a repository to list available skills')
  .option('--branch <branch>', 'Branch to explore (default: main)', 'main')
  .action(async (repoUrl, options) => {
    try {
      console.log(`Exploring repository: ${repoUrl}`);
      
      // Show progress for long-running operations
      const progressInterval = setInterval(() => {
        process.stdout.write('.');
      }, 1000);

      try {
        const skills = await manager.listRepositorySkills(repoUrl);
        clearInterval(progressInterval);
        console.log(''); // New line after progress dots
        
        if (skills.length > 0) {
          console.log(`Available skills in ${repoUrl}:`);
          skills.forEach(skill => console.log(`  - ${skill}`));
        } else {
          console.log('No skills found in repository');
        }
      } catch (error) {
        clearInterval(progressInterval);
        console.log(''); // New line after progress dots
        throw error;
      }
    } catch (error) {
      console.error(`✗ ${error.message}`);
      process.exit(1);
    }
  });

program.parse();