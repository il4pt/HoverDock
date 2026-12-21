// Packs a finished release build as an MSIX for the Microsoft Store. Windows only, needs the Windows SDK.
//
//   npx tauri build --no-bundle --config src-tauri/ffmpeg.conf.json
//   node scripts/build-msix.mjs
//
// Copy the three values from Partner Center (Product identity) into src-tauri/msix/identity.json first.
// The result is not signed: the Store signs it after the upload.
import { execFileSync } from 'node:child_process';
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const root = join(import.meta.dirname, '..'), tauri = join(root, 'src-tauri');
const { version } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
const id = JSON.parse(readFileSync(join(tauri, 'msix/identity.json'), 'utf8'));
const exe = join(tauri, 'target/release/HoverDock.exe');
if (!existsSync(exe)) throw Error('Build the app first: ' + exe);

const kits = 'C:/Program Files (x86)/Windows Kits/10/bin';
const sdk = readdirSync(kits).filter((v) => existsSync(join(kits, v, 'x64/makeappx.exe'))).sort((a, b) => a.localeCompare(b, 'en', { numeric: true })).pop();
if (!sdk) throw Error('Install the Windows SDK, makeappx.exe is missing');
const tool = (name, ...args) => execFileSync(join(kits, sdk, 'x64', name + '.exe'), args, { stdio: ['ignore', 'pipe', 'inherit'] });

const work = join(tauri, 'target/msix'), app = join(work, 'app'), out = join(work, `HoverDock-${version}-x64.msix`);
rmSync(work, { recursive: true, force: true });
const put = (from, to) => { mkdirSync(dirname(join(app, to)), { recursive: true }); copyFileSync(from, join(app, to)); };

put(exe, 'HoverDock.exe');
cpSync(join(tauri, 'helper'), join(app, 'helper'), { recursive: true });
for (const f of ['ffmpeg.exe', 'FFMPEG-LICENSE.txt']) put(join(root, 'bin', f), 'bin/' + f);

const icon = (name) => join(tauri, 'icons', name);
for (const s of ['44x44', '71x71', '150x150', '310x310']) put(icon(`Square${s}Logo.png`), `Assets/Square${s}Logo.png`);
put(icon('StoreLogo.png'), 'Assets/StoreLogo.png');
put(join(tauri, 'msix/Wide310x150Logo.png'), 'Assets/Wide310x150Logo.png');
// Without these the taskbar draws the icon on a coloured plate.
for (const [size, file] of Object.entries({ 32: '32x32.png', 44: 'Square44x44Logo.png', 64: '64x64.png', 256: '128x128@2x.png' })) {
  for (const form of ['unplated', 'lightunplated']) put(icon(file), `Assets/Square44x44Logo.targetsize-${size}_altform-${form}.png`);
}

const xml = (s) => String(s).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const values = { NAME: id.name, PUBLISHER: id.publisher, DISPLAY: id.publisherDisplayName, VERSION: version + '.0' };
const manifest = join(app, 'AppxManifest.xml');
writeFileSync(manifest, readFileSync(join(tauri, 'msix/AppxManifest.xml'), 'utf8').replace(/\$([A-Z]+)/g, (_, k) => xml(values[k])));

const config = join(work, 'priconfig.xml');
tool('makepri', 'createconfig', '/cf', config, '/dq', 'en-US', '/o');
tool('makepri', 'new', '/pr', app, '/cf', config, '/mn', manifest, '/of', join(app, 'resources.pri'), '/o');
tool('makeappx', 'pack', '/d', app, '/p', out, '/o');

console.log(`${out}\n${(statSync(out).size / 1e6).toFixed(1)} MB`);
if (id.publisher === 'CN=HoverDock') console.log('identity.json still has the test identity. The Store refuses this package.');
