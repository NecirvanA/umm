import { ServerInfo, ServerMessage } from './types';

export function isTauriApp(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function startHostServer(port = 7777): Promise<ServerInfo | null> {
  if (!isTauriApp()) return null;
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<ServerInfo>('start_host_server', { port });
}

export async function getHostServerInfo(): Promise<ServerInfo | null> {
  if (isTauriApp()) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke<ServerInfo>('get_host_server_info');
  }
  try {
    const res = await fetch('/api/info');
    if (res.ok) return (await res.json()) as ServerInfo;
  } catch {
    // ignore when running Vite standalone without server
  }
  return null;
}

export function normalizeWsUrl(rawAddress: string): string {
  let addr = rawAddress.trim();
  if (!addr) {
    if (typeof window !== 'undefined' && !isTauriApp() && window.location.host) {
      const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
      return `${proto}//${window.location.host}/ws`;
    }
    return 'ws://127.0.0.1:7777/ws';
  }
  if (addr.startsWith('ws://') || addr.startsWith('wss://')) {
    return addr.endsWith('/ws') ? addr : `${addr.replace(/\/$/, '')}/ws`;
  }
  if (addr.startsWith('http://')) {
    addr = addr.slice(7);
    return `ws://${addr.replace(/\/$/, '')}/ws`;
  }
  if (addr.startsWith('https://')) {
    addr = addr.slice(8);
    return `wss://${addr.replace(/\/$/, '')}/ws`;
  }
  // Bare IP or host:port
  const withPort = addr.includes(':') ? addr : `${addr}:7777`;
  return `ws://${withPort}/ws`;
}

export class GameSocket {
  private ws: WebSocket | null = null;
  private onMsg: (msg: ServerMessage) => void;
  private onStatus: (status: 'connecting' | 'open' | 'closed', reason?: string) => void;
  private pingTimer: number | null = null;

  constructor(
    onMsg: (msg: ServerMessage) => void,
    onStatus: (status: 'connecting' | 'open' | 'closed', reason?: string) => void
  ) {
    this.onMsg = onMsg;
    this.onStatus = onStatus;
  }

  public connect(wsUrl: string): Promise<void> {
    this.close();
    this.onStatus('connecting');
    return new Promise((resolve, reject) => {
      let settled = false;
      const ws = new WebSocket(wsUrl);
      this.ws = ws;

      ws.onopen = () => {
        settled = true;
        this.onStatus('open');
        this.pingTimer = window.setInterval(() => {
          this.send({ type: 'ping' });
        }, 20000);
        resolve();
      };

      ws.onmessage = (ev) => {
        try {
          const parsed = JSON.parse(ev.data) as ServerMessage;
          this.onMsg(parsed);
        } catch {
          // ignore malformed payload
        }
      };

      ws.onerror = () => {
        if (!settled) {
          settled = true;
          reject(new Error(`Could not connect to server at ${wsUrl}`));
        }
      };

      ws.onclose = (ev) => {
        if (this.pingTimer !== null) {
          clearInterval(this.pingTimer);
          this.pingTimer = null;
        }
        if (this.ws === ws) {
          this.ws = null;
          this.onStatus('closed', ev.reason || undefined);
        }
      };
    });
  }

  public send(payload: Record<string, unknown>) {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(payload));
    }
  }

  public close() {
    if (this.pingTimer !== null) {
      clearInterval(this.pingTimer);
      this.pingTimer = null;
    }
    if (this.ws) {
      const old = this.ws;
      this.ws = null;
      old.onclose = null;
      old.close();
    }
  }
}

export function getSavedToken(): string | null {
  try {
    return sessionStorage.getItem('umm_session_token');
  } catch {
    return null;
  }
}

export function saveToken(token: string) {
  try {
    sessionStorage.setItem('umm_session_token', token);
  } catch {
    // ignore
  }
}

export function getSavedDeviceId(): string {
  try {
    const saved = localStorage.getItem('umm_device_id');
    if (saved) return saved;

    const deviceId =
      typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
        ? crypto.randomUUID()
        : `${Date.now()}-${Math.random().toString(36).slice(2)}`;
    localStorage.setItem('umm_device_id', deviceId);
    return deviceId;
  } catch {
    return `${Date.now()}-${Math.random().toString(36).slice(2)}`;
  }
}

export function getSavedName(): string {
  try {
    return localStorage.getItem('umm_player_name') || '';
  } catch {
    return '';
  }
}

export function saveName(name: string) {
  try {
    localStorage.setItem('umm_player_name', name);
  } catch {
    // ignore
  }
}

export function getSavedAddress(): string {
  try {
    return localStorage.getItem('umm_server_address') || '';
  } catch {
    return '';
  }
}

export function saveAddress(addr: string) {
  try {
    localStorage.setItem('umm_server_address', addr);
  } catch {
    // ignore
  }
}
