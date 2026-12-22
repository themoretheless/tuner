// Target-specific Rust inventory, including build dependencies but excluding dev-only crates.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { writeFile } from 'node:fs/promises';
import { basename } from 'node:path';

const [archive, target] = process.argv.slice(2);
if (!archive || !target) throw new Error('Expected archive and Rust target');
const tree = execFileSync('cargo', [
  'tree', '--locked', '--target', target, '-p', 'guitar-tuner-egui',
  '--edges', 'normal,build', '--prefix', 'none', '--format', '{p}',
], { encoding: 'utf8' });

const components = new Map();
for (const line of tree.trim().split(/\r?\n/)) {
  const match = /^(\S+) v(\S+)(?: |$)/.exec(line);
  if (!match) throw new Error('Unexpected cargo tree output');
  const [, name, version] = match;
  const ref = name + '@' + version;
  const local = line.includes(' (') && !line.startsWith(name + ' v' + version + ' (*)');
  components.set(ref, {
    name, version, type: name === 'guitar-tuner-egui' ? 'application' : 'library',
    'bom-ref': ref,
    ...(!local && { purl: 'pkg:cargo/' + name + '@' + encodeURIComponent(version) }),
  });
}
const app = [...components.values()].find(c => c.type === 'application');
if (!app) throw new Error('Missing native application in dependency graph');
components.delete(app['bom-ref']);
const hash = createHash('sha256');
for await (const chunk of createReadStream(archive)) hash.update(chunk);
const digest = hash.digest('hex');
const inventory = {
  bomFormat: 'CycloneDX', specVersion: '1.5', version: 1,
  metadata: {
    component: { ...app, hashes: [{ alg: 'SHA-256', content: digest }] },
    properties: [{ name: 'tuner:rust-target', value: target }],
  },
  components: [...components.values()],
};
await writeFile(archive + '.cdx.json', JSON.stringify(inventory, null, 2) + '\n');
await writeFile(archive + '.sha256', digest + '  ' + basename(archive) + '\n');
