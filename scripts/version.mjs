// Run before committing/tagging a release. No dependencies or network access.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = file => fs.readFileSync(path.join(root, file), 'utf8');
const packageJson = JSON.parse(read('package.json'));
function isoWeek(date) {
  const d = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate()));
  d.setUTCDate(d.getUTCDate() + 4 - (d.getUTCDay() || 7));
  const year = d.getUTCFullYear();
  return [year, Math.ceil((((d - new Date(Date.UTC(year, 0, 1))) / 86400000) + 1) / 7)];
}
const mode = process.argv[2];
let version = mode === '--check' ? packageJson.version : mode;
if (mode === '--next') {
  const [year, week] = isoWeek(new Date());
  const [oldYear, oldWeek, patch] = packageJson.version.split('.').map(Number);
  version = `${year}.${week}.${oldYear === year && oldWeek === week ? patch + 1 : 0}`;
}
if (!version || !/^[1-9]\d{3}\.(?:[1-9]|[1-4]\d|5[0-3])\.(?:0|[1-9]\d*)$/.test(version)) {
  throw new Error('Usage: node scripts/version.mjs <YYYY.W.N>|--next|--check');
}
const [year, week, patch] = version.split('.').map(Number);
if (year < 2000 || year > 2255 || patch > 65535) throw new Error('Version cannot be represented in the Windows MSI mapping');
const msi = `${year - 2000}.${week}.${patch}`;
const files = new Map();
for (const file of ['package.json', 'package-lock.json', 'src-tauri/tauri.conf.json']) {
  const value = JSON.parse(read(file)); value.version = version;
  if (file === 'package-lock.json') value.packages[''].version = version;
  if (file === 'src-tauri/tauri.conf.json') {
    value.bundle.windows.wix ??= {};
    value.bundle.windows.wix.version = msi;
  }
  files.set(file, JSON.stringify(value, null, 2) + '\n');
}
for (const file of ['Cargo.toml', 'src-tauri/Cargo.toml']) {
  files.set(file, read(file).replace(/^version = "[^"]+"$/m, `version = "${version}"`));
}
for (const file of ['Cargo.lock', 'src-tauri/Cargo.lock']) {
  files.set(file, read(file).replace(/(name = "(?:open-speech-server|open-speech-studio|speech-core|speech-ffi)"\nversion = ")[^"]+"/g, `$1${version}"`));
}
if (mode === '--check') {
  for (const [file, expected] of files) {
    if (read(file) !== expected) throw new Error(`Version mismatch in ${file}; run the version script`);
  }
  if (process.env.GITHUB_REF_TYPE === 'tag' && process.env.GITHUB_REF_NAME !== `v${version}`) throw new Error('Release tag does not match the committed version');
  console.log(`All version fields match ${version}; MSI ${msi}`);
} else {
  for (const [file, value] of files) fs.writeFileSync(path.join(root, file), value);
  console.log(`Set version ${version}; MSI ${msi}. Commit these files before tagging v${version}.`);
}
