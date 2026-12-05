// Copy official documentation/workflow data without installing agent configuration.
// Archive members are streamed to regular files; archive links are never extracted.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { createRequire } from 'node:module';
import { pipeline } from 'node:stream/promises';
const require = createRequire('/usr/local/lib/node_modules/npm/package.json');
const tar = require('tar');

const version = '7.0.0';
const integrity = 'aIQx6EVG94lYF0B6CR9LZY0Su+rfhekljIgEdCrAvB/YwIeL9heJYgDDXvKn/2XIbuggNLAs512JmWmAodGMng==';
const [cache, destination] = process.argv.slice(2);
if (!cache || !destination || process.argv.length !== 4) throw Error('Usage: sync-docs.mjs cache new-or-verified-destination');
const packageArchive = path.join(cache, `rea-agents-${version}.tgz`);
const sourceArchive = path.join(cache, `rea-agents-${version}-source.tar.gz`);
const digest = (bytes, algorithm = 'sha256', encoding = 'hex') => crypto.createHash(algorithm).update(bytes).digest(encoding);
if (digest(fs.readFileSync(packageArchive), 'sha512', 'base64') !== integrity) throw Error('Official npm package integrity mismatch');
if (digest(fs.readFileSync(sourceArchive)) !== '2a7a08642669cf28f153e8600fbbc1206ca21ea94986c337d7b5a54e6ff67434') throw Error('Tagged source archive identity mismatch');
async function members(file, prefix, select) {
  const rows = []; const seen = new Set(); let total = 0;
  const Parser = tar.Parser ?? tar.Parse;
  const parser = new Parser({ strict: true, onReadEntry(entry) {
    const name = entry.path;
    if (name.startsWith('/') || name.includes('\\') || name.split('/').includes('..') || name.includes('\0') || !name.startsWith(prefix)) throw Error('Unsafe archive member');
    const relative = name.slice(prefix.length);
    if (name.endsWith('/') || !select(relative)) { entry.resume(); return; }
    if (!['File', 'OldFile'].includes(entry.type) || seen.has(relative) || entry.size > 32 * 1024 * 1024) throw Error('Unsupported, duplicate or oversized documentation member');
    seen.add(relative); total += entry.size;
    if (total > 256 * 1024 * 1024) throw Error('Documentation exceeds bounded copy size');
    const chunks = [];
    entry.on('data', chunk => chunks.push(chunk));
    entry.on('end', () => rows.push({ relative, bytes: Buffer.concat(chunks) }));
    entry.resume();
  }});
  await pipeline(fs.createReadStream(file), parser);
  return rows;
}
const source = await members(sourceArchive, `rea-rea-agents-${version}/`, relative => relative.startsWith('docs/') || ['package.json','README.md','LICENSE','CHANGELOG.md','THIRD_PARTY_NOTICES.md'].includes(relative));
const agents = await members(packageArchive, 'package/', relative => relative.startsWith('skills/') || relative.startsWith('.cursor-plugin/skills/') || ['package.json','README.md','LICENSE','THIRD_PARTY_NOTICES.md','.codex-plugin/plugin.json','.codex-plugin/mcp.json','.claude-plugin/plugin.json','.cursor-plugin/plugin.json','mcp.json'].includes(relative));
if (JSON.parse(source.find(row => row.relative === 'package.json').bytes).version !== version || JSON.parse(agents.find(row => row.relative === 'package.json').bytes).version !== version) throw Error('Source/package version mismatch');
const selected = [...source, ...agents.map(row => ({ ...row, relative: 'agents/' + row.relative }))].sort((a,b) => a.relative.localeCompare(b.relative, 'en'));
if (!selected.some(row => row.relative.endsWith('/SKILL.md'))) throw Error('Published agent workflow is missing');
const existing = fs.existsSync(path.join(destination, 'SOURCE.json'));
fs.mkdirSync(destination, { recursive: true });
if (!existing && fs.readdirSync(destination).length) throw Error('Destination must be empty or an intact prior mirror');
const files = {};
for (const row of selected) {
  const relative = row.relative;
  if (path.posix.normalize(relative) !== relative || relative.split('/').some(part => !part || part === '.' || part === '..')) throw Error('Unsafe mirror path');
  const bytes = row.bytes;
  files[relative] = digest(bytes);
  const output = path.join(destination, ...relative.split('/'));
  if (existing) {
    if (!fs.lstatSync(output).isFile() || digest(fs.readFileSync(output)) !== files[relative]) throw Error(`Modified mirror file: ${relative}`);
  } else {
    fs.mkdirSync(path.dirname(output), { recursive: true });
    fs.writeFileSync(output, bytes, { flag: 'wx' });
  }
}
const provenance = { version, source: `https://github.com/morluto/rea/tree/rea-agents-${version}`, release: `https://github.com/morluto/rea/releases/tag/rea-agents-${version}`, sourceArchiveSha256: digest(fs.readFileSync(sourceArchive)), npmIntegrity: 'sha512-' + integrity, files };
const encoded = JSON.stringify(provenance, null, 2) + '\n';
const marker = path.join(destination, 'SOURCE.json');
if (existing) {
  if (fs.readFileSync(marker, 'utf8') !== encoded) throw Error('Mirror provenance differs from cached official archives');
} else fs.writeFileSync(marker, encoded, { flag: 'wx' });
console.log(`${existing ? 'Verified' : 'Copied'} REA ${version}: ${selected.length} documentation/workflow files; no agent configuration installed.`);
