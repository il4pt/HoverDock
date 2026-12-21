// Writes latest.yml for a finished installer and signs it.
//
//   node scripts/sign-update.mjs keygen
//   node scripts/sign-update.mjs sign <installer.exe> <latest.yml>
//
// The private key is read from HD_UPDATE_KEY, or from ~/.hoverdock/update-key.pem.
// Keep it out of the repository and off the web server, and keep a backup. Without it,
// installed copies refuse every further update.
import { createHash, createPrivateKey, createPublicKey, generateKeyPairSync, sign, verify } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join } from 'node:path';

const KEY = process.env.HD_UPDATE_KEY || join(homedir(), '.hoverdock', 'update-key.pem');
const root = join(import.meta.dirname, '..');
// The last 32 bytes of the DER form are the raw key.
const raw = (key) => createPublicKey(key).export({ type: 'spki', format: 'der' }).subarray(-32).toString('base64');
const embedded = () => readFileSync(join(root, 'src-tauri/src/features/updater.rs'), 'utf8').match(/PUBLIC_KEY: &str = "([^"]*)"/)[1];

function keygen() {
  if (existsSync(KEY)) throw Error(`${KEY} already exists. Delete it yourself if you really want a new key.`);
  const { privateKey } = generateKeyPairSync('ed25519');
  mkdirSync(dirname(KEY), { recursive: true });
  writeFileSync(KEY, privateKey.export({ type: 'pkcs8', format: 'pem' }), { mode: 0o600, flag: 'wx' });
  console.log(`Private key: ${KEY}\nPublic key for updater.rs: ${raw(privateKey)}`);
}

function signFile(installer, out) {
  const key = createPrivateKey(readFileSync(KEY));
  if (raw(key) !== embedded()) throw Error('This key does not match PUBLIC_KEY in updater.rs');
  const { version } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
  const data = readFileSync(installer);
  const path = basename(installer);
  const sha512 = createHash('sha512').update(data).digest('base64');
  // Must stay the same as signed_by in updater.rs.
  const text = Buffer.from(`hoverdock-update\n${version}\n${path}\n${sha512}\n`);
  const signature = sign(null, text, key);
  if (!verify(null, text, createPublicKey(key), signature)) throw Error('The signature could not be verified');
  writeFileSync(out, `version: ${version}
files:
  - url: ${path}
    sha512: ${sha512}
    size: ${data.length}
path: ${path}
sha512: ${sha512}
signature: ${signature.toString('base64')}
releaseDate: '${new Date().toISOString()}'
`);
  console.log(`${out}: version ${version}, ${data.length} bytes`);
}

const [cmd, a, b] = process.argv.slice(2);
if (cmd === 'keygen') keygen();
else if (cmd === 'sign' && a && b) signFile(a, b);
else { console.error('Usage: sign-update.mjs keygen | sign <installer.exe> <latest.yml>'); process.exit(1); }
