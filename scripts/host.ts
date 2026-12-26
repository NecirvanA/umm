import { spawn, type Subprocess } from 'bun';
import { existsSync } from 'node:fs';

const PORT = process.env.PORT || '7777';
const SERVER_BIN = './src-tauri/target/release/umm-server';
const DIST_INDEX = './dist/index.html';
const USE_SSH = process.argv.includes('--ssh');
const USE_PINGGY = process.argv.includes('--pinggy');

async function runCheck(cmd: string[], label: string) {
  console.log(`→ ${label}...`);
  const p = spawn(cmd, { stdout: 'inherit', stderr: 'inherit' });
  const code = await p.exited;
  if (code !== 0) {
    console.error(`✖ ${label} failed (exit ${code})`);
    process.exit(code);
  }
}

if (!existsSync(DIST_INDEX)) {
  await runCheck(['bun', 'run', 'build'], 'Building frontend (dist/)');
}
if (!existsSync(SERVER_BIN)) {
  await runCheck(
    [
      'cargo',
      'build',
      '--release',
      '--manifest-path',
      'src-tauri/Cargo.toml',
      '--no-default-features',
      '--bin',
      'umm-server',
    ],
    'Building release server (umm-server)'
  );
}

const children: Subprocess[] = [];
let shuttingDown = false;

function shutdown() {
  if (shuttingDown) return;
  shuttingDown = true;
  console.log('\nStopping server and tunnel...');
  for (const c of children) {
    try {
      c.kill();
    } catch {
      // ignore
    }
  }
  process.exit(0);
}

process.on('SIGINT', shutdown);
process.on('SIGTERM', shutdown);

const server = spawn([SERVER_BIN], {
  env: { ...process.env, PORT, STATIC_DIR: './dist' },
  stdout: 'inherit',
  stderr: 'inherit',
});
children.push(server);

// Wait briefly so the server binds before cloudflared connects
await new Promise((r) => setTimeout(r, 350));

console.log(`→ Local URL: http://127.0.0.1:${PORT}`);
const tunnelCmd = USE_PINGGY
  ? [
      'ssh',
      '-p',
      '443',
      '-T',
      '-o',
      'BatchMode=yes',
      '-o',
      'StrictHostKeyChecking=no',
      '-o',
      'ConnectTimeout=10',
      '-o',
      'ServerAliveInterval=30',
      '-R0:127.0.0.1:' + PORT,
      'free.pinggy.io',
    ]
  : USE_SSH
  ? [
      'ssh',
      '-T',
      '-o',
      'BatchMode=yes',
      '-o',
      'StrictHostKeyChecking=no',
      '-o',
      'ConnectTimeout=10',
      '-o',
      'ServerAliveInterval=30',
      '-R',
      `80:127.0.0.1:${PORT}`,
      'nokey@localhost.run',
    ]
  : ['cloudflared', 'tunnel', '--edge-ip-version', '4', '--url', `http://127.0.0.1:${PORT}`];

console.log(
  USE_PINGGY
    ? '→ Opening free Pinggy HTTPS tunnel (port 443)...'
    : USE_SSH
    ? '→ Opening free localhost.run HTTPS tunnel via SSH...'
    : '→ Opening free Cloudflare HTTPS tunnel (IPv4)...'
);

const tunnel = spawn(tunnelCmd, { stdout: 'pipe', stderr: 'pipe', stdin: 'ignore' });
children.push(tunnel);

let printedUrl = false;
const urlRegex = USE_PINGGY
  ? /https:\/\/[a-z0-9.-]+\.pinggy\.(link|io|online)/i
  : USE_SSH
  ? /https:\/\/[a-z0-9-]+\.lhr\.life/i
  : /https:\/\/(?!api\.)[a-z0-9-]+\.trycloudflare\.com/i;
const recentTunnelLogs: string[] = [];

async function watchStream(stream: ReadableStream<Uint8Array> | null) {
  if (!stream) return;
  const reader = stream.getReader();
  const decoder = new TextDecoder();
  let buf = '';
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    const chunk = decoder.decode(value, { stream: true });
    for (const line of chunk.split(/\r?\n/)) {
      const trimmed = line.trim();
      if (trimmed) {
        recentTunnelLogs.push(trimmed);
        if (recentTunnelLogs.length > 25) recentTunnelLogs.shift();
        if (!printedUrl) {
          console.log(`  [tunnel] ${trimmed}`);
        }
      }
    }
    buf += chunk;
    const match = buf.match(urlRegex);
    if (match && !printedUrl) {
      printedUrl = true;
      const publicUrl = match[0];
      console.log('');
      console.log('════════════════════════════════════════════════════');
      console.log("  🎮  Can't Say Umm! is LIVE for your friends!");
      console.log(`  Public link:  ${publicUrl}`);
      console.log(`  Local link:   http://localhost:${PORT}`);
      console.log('  Press Ctrl+C when you are done playing.');
      console.log('════════════════════════════════════════════════════');
      console.log('');
    }
    if (buf.length > 4096) {
      buf = buf.slice(-1024);
    }
  }
}

const s1 = watchStream(tunnel.stdout);
const s2 = watchStream(tunnel.stderr);

await Promise.race([
  server.exited.then((code) => {
    if (!shuttingDown) {
      console.error(`Server exited with code ${code}`);
      shutdown();
    }
  }),
  tunnel.exited.then(async (code) => {
    await Promise.race([Promise.allSettled([s1, s2]), new Promise((r) => setTimeout(r, 250))]);
    if (!shuttingDown) {
      console.error(`\nTunnel exited with code ${code}`);
      if (recentTunnelLogs.length > 0) {
        console.error('--- tunnel output ---');
        for (const line of recentTunnelLogs) {
          console.error(line);
        }
      }
      if (!USE_SSH) {
        console.error('\nTip: Cloudflare quick tunnels sometimes time out on some networks/VPNs.');
        console.error('     Try the free SSH tunnel fallback instead:');
        console.error('       bun run host:alt');
      }
      console.error('\nLocal/LAN server is still running! Press Ctrl+C to stop.');
      await server.exited;
    }
  }),
]);
