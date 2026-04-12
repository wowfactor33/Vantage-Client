import fs from 'node:fs';
import path from 'node:path';

const rootDir = process.cwd();
const tauriConfigPath = path.join(rootDir, 'src-tauri', 'tauri.conf.json');
const cargoTomlPath = path.join(rootDir, 'src-tauri', 'Cargo.toml');
const bundleDir = path.join(rootDir, 'src-tauri', 'target', 'release', 'bundle');

function parseArgs(argv) {
  const options = {
    baseUrl: process.env.VANTAGE_UPDATE_BASE_URL || '',
    outputDir: process.env.VANTAGE_UPDATE_OUTPUT_DIR || path.join(rootDir, 'release-feed'),
    notesFile: process.env.VANTAGE_UPDATE_NOTES_FILE || '',
    channel: process.env.VANTAGE_UPDATE_CHANNEL || 'stable',
  };

  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === '--base-url') {
      options.baseUrl = argv[index + 1] || '';
      index += 1;
    } else if (token === '--output-dir') {
      options.outputDir = argv[index + 1] || options.outputDir;
      index += 1;
    } else if (token === '--notes-file') {
      options.notesFile = argv[index + 1] || '';
      index += 1;
    } else if (token === '--channel') {
      options.channel = argv[index + 1] || options.channel;
      index += 1;
    }
  }

  return options;
}

function readText(filePath) {
  return fs.readFileSync(filePath, 'utf8');
}

function readJson(filePath) {
  return JSON.parse(readText(filePath));
}

function ensureDir(dirPath) {
  fs.mkdirSync(dirPath, { recursive: true });
}

function normalizeBaseUrl(value) {
  return value.trim().replace(/\/+$/, '');
}

function inferGithubPagesBaseUrl() {
  if (!fs.existsSync(cargoTomlPath)) {
    return '';
  }

  const cargoToml = readText(cargoTomlPath);
  const repositoryMatch = cargoToml.match(/^\s*repository\s*=\s*"https:\/\/github\.com\/([^"\s]+)"/m);
  if (!repositoryMatch) {
    return '';
  }

  const slug = repositoryMatch[1].replace(/\.git$/, '');
  const [owner, repo] = slug.split('/');
  if (!owner || !repo) {
    return '';
  }

  return `https://${owner}.github.io/${repo}`;
}

function releaseNotes(notesFile, version) {
  if (notesFile) {
    return fs.readFileSync(path.resolve(rootDir, notesFile), 'utf8').trim();
  }

  return `Vantage ${version} release. Downloaded through the built-in updater.`;
}

function buildIndexHtml({ version, channel, latestUrl, notes, platforms }) {
  const platformRows = Object.entries(platforms)
    .map(([platform, data]) => {
      const safeUrl = String(data.url);
      return `<li><strong>${platform}</strong> <a href="${safeUrl}">${safeUrl}</a></li>`;
    })
    .join('\n');

  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Vantage Updates</title>
    <style>
      body {
        margin: 0;
        min-height: 100vh;
        font-family: Inter, ui-sans-serif, system-ui, sans-serif;
        background: linear-gradient(180deg, #0b1120, #111827);
        color: #e5eefc;
        display: grid;
        place-items: center;
        padding: 32px;
      }
      .card {
        width: min(760px, 100%);
        background: rgba(15, 23, 42, 0.92);
        border: 1px solid rgba(96, 165, 250, 0.24);
        border-radius: 24px;
        padding: 28px;
        box-shadow: 0 20px 60px rgba(0, 0, 0, 0.35);
      }
      .eyebrow {
        text-transform: uppercase;
        letter-spacing: 0.18em;
        font-size: 12px;
        font-weight: 800;
        color: #60a5fa;
      }
      h1 { margin: 10px 0 12px; font-size: 38px; line-height: 1.05; }
      p, li { color: #c2d2ee; line-height: 1.6; }
      code {
        background: rgba(148, 163, 184, 0.12);
        padding: 2px 8px;
        border-radius: 999px;
      }
      a { color: #7dd3fc; }
      ul { padding-left: 20px; }
      .box {
        margin-top: 18px;
        padding: 18px;
        border-radius: 18px;
        background: rgba(2, 6, 23, 0.45);
        border: 1px solid rgba(148, 163, 184, 0.14);
      }
    </style>
  </head>
  <body>
    <main class="card">
      <div class="eyebrow">Vantage Release Feed</div>
      <h1>GitHub-hosted updater feed</h1>
      <p>This static page is here so the GitHub Pages deployment has a visible landing page. The actual updater manifest is <a href="${latestUrl}">${latestUrl}</a>.</p>
      <div class="box">
        <p><strong>Channel:</strong> <code>${channel}</code></p>
        <p><strong>Latest version:</strong> <code>${version}</code></p>
        <p><strong>Release notes:</strong> ${notes}</p>
      </div>
      <div class="box">
        <p><strong>Updater artifacts</strong></p>
        <ul>
          ${platformRows}
        </ul>
      </div>
    </main>
  </body>
</html>
`;
}

function normalizeArch(arch) {
  if (arch === 'arm64') return 'aarch64';
  if (arch === 'x64') return 'x86_64';
  return arch;
}

function inferPlatform(filePath, fileName) {
  const lower = fileName.toLowerCase();
  const normalizedArch = normalizeArch(process.arch);

  if (lower.endsWith('.app.tar.gz')) {
    if (lower.includes('aarch64') || lower.includes('arm64')) return 'darwin-aarch64';
    if (lower.includes('x64') || lower.includes('x86_64')) return 'darwin-x86_64';
    return `darwin-${normalizedArch}`;
  }

  if (lower.endsWith('.appimage.tar.gz')) {
    if (lower.includes('aarch64') || lower.includes('arm64')) return 'linux-aarch64';
    if (lower.includes('x64') || lower.includes('x86_64')) return 'linux-x86_64';
    return `linux-${normalizedArch}`;
  }

  if (lower.endsWith('.nsis.zip') || lower.endsWith('.msi.zip')) {
    if (lower.includes('aarch64') || lower.includes('arm64')) return 'windows-aarch64';
    if (lower.includes('x64') || lower.includes('x86_64')) return 'windows-x86_64';
    return `windows-${normalizedArch}`;
  }

  return null;
}

function collectUpdaterArtifacts(dirPath, entries = []) {
  if (!fs.existsSync(dirPath)) {
    return entries;
  }

  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const entryPath = path.join(dirPath, entry.name);
    if (entry.isDirectory()) {
      collectUpdaterArtifacts(entryPath, entries);
      continue;
    }

    const platform = inferPlatform(entryPath, entry.name);
    if (!platform) {
      continue;
    }

    const signaturePath = `${entryPath}.sig`;
    if (!fs.existsSync(signaturePath)) {
      throw new Error(`Missing updater signature for ${entry.name}. Rebuild with updater artifacts enabled and signing configured.`);
    }

    entries.push({
      platform,
      artifactPath: entryPath,
      artifactName: entry.name,
      signaturePath,
      signatureName: `${entry.name}.sig`,
      signature: fs.readFileSync(signaturePath, 'utf8').trim(),
    });
  }

  return entries;
}

function main() {
  const options = parseArgs(process.argv.slice(2));
  const inferredBaseUrl = inferGithubPagesBaseUrl();
  const baseUrl = normalizeBaseUrl(options.baseUrl || inferredBaseUrl);
  if (!baseUrl) {
    throw new Error('Missing --base-url and could not infer a GitHub Pages URL from src-tauri/Cargo.toml. Example: node scripts/prepare-updater-release.mjs --base-url https://downloads.example.com/vantage');
  }

  const tauriConfig = readJson(tauriConfigPath);
  const version = tauriConfig.version;
  const notes = releaseNotes(options.notesFile, version);
  const pubDate = new Date().toISOString();
  const artifacts = collectUpdaterArtifacts(bundleDir);

  if (!artifacts.length) {
    throw new Error('No updater artifacts were found. Run a fresh Tauri release build first so .app.tar.gz / .sig files exist.');
  }

  const channelDir = path.resolve(rootDir, options.outputDir, options.channel);
  const versionDir = path.join(channelDir, version);
  ensureDir(versionDir);

  const platforms = {};

  for (const artifact of artifacts) {
    const artifactTarget = path.join(versionDir, artifact.artifactName);
    const signatureTarget = path.join(versionDir, artifact.signatureName);
    fs.copyFileSync(artifact.artifactPath, artifactTarget);
    fs.copyFileSync(artifact.signaturePath, signatureTarget);

    platforms[artifact.platform] = {
      signature: artifact.signature,
      url: `${baseUrl}/${options.channel}/${version}/${encodeURIComponent(artifact.artifactName)}`,
    };
  }

  const manifest = {
    version,
    notes,
    pub_date: pubDate,
    platforms,
  };

  const latestUrl = `${baseUrl}/${options.channel}/latest.json`;
  fs.writeFileSync(path.join(channelDir, '.nojekyll'), '');
  fs.writeFileSync(path.join(channelDir, 'index.html'), buildIndexHtml({
    version,
    channel: options.channel,
    latestUrl,
    notes,
    platforms,
  }));
  fs.writeFileSync(path.join(channelDir, 'latest.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  fs.writeFileSync(path.join(versionDir, 'latest.json'), `${JSON.stringify(manifest, null, 2)}\n`);

  console.log(`Prepared updater feed in ${channelDir}`);
  console.log(`Upload ${channelDir} to ${baseUrl}/${options.channel}/`);
  console.log(`Updater endpoint: ${latestUrl}`);
}

try {
  main();
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
}
