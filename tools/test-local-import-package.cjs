// Exercise the shipped helper with a mixed-provider consent selection.
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const crypto = require('node:crypto');
const cp = require('node:child_process');
const binary = path.resolve(process.argv[2] || '');
if (!process.argv[2] || !fs.statSync(binary).isFile()) throw Error('Pass the extracted helper executable');
const root = fs.mkdtempSync(path.join(os.tmpdir(), 'miilo-helper-consent-'));
fs.chmodSync(root, 0o700);
try {
  const kinds = ['codex', 'antigravity'];
  const provider = kind => kind + '-' + crypto.createHash('sha256').update('release-probe').digest('hex').slice(0, 16);
  const snapshot = path.join(root, 'snapshot.json');
  fs.writeFileSync(snapshot, JSON.stringify({
    protocolVersion: '0.1', snapshotId: 'release-probe', cursor: 'probe:1',
    observedAt: new Date().toISOString(),
    providers: kinds.map(kind => ({ id: provider(kind), name: kind + ' sandbox',
      kind: 'coding_agent', health: 'healthy', capabilities: { observe: ['sessions'], control: [], features: {} } })),
    workItems: [], actors: [], attempts: [], artifacts: [], evidence: [], attention: []
  }), { mode: 0o600 });
  const selection = path.join(root, 'local.json');
  fs.writeFileSync(selection, JSON.stringify({ version: 2, mode: 'local', snapshotFile: snapshot,
    sessions: kinds.map(kind => ({ kind, id: 'release-probe' })) }), { mode: 0o600 });
  const env = { ...process.env, MIILO_OWL_CONFIG_DIR: path.join(root, 'config') };
  delete env.GH_TOKEN; delete env.GITHUB_TOKEN;
  const reply = JSON.parse(cp.execFileSync(binary, ['connect-local', selection], {
    encoding: 'utf8', env, timeout: 15000, stdio: ['ignore', 'pipe', 'pipe']
  }));
  if (reply.status !== 'connected' || reply.sessions !== 2) throw Error('Packaged helper cannot register the mixed provider selection');
  const config = JSON.parse(fs.readFileSync(path.join(root, 'config/config.json'), 'utf8'));
  if (config.endpoints.length !== 1 || config.endpoints[0].allowActions !== false ||
      config.endpoints[0].token || config.endpoints[0].tokenFile) {
    throw Error('Local observation registration changed authority or carried credentials');
  }
  console.log('Packaged helper registered Codex + Antigravity without credentials or control authority.');
} finally {
  fs.rmSync(root, { recursive: true, force: true });
}
