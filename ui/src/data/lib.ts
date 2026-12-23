// Shared types and helpers for the window: the dashboard's data shapes (from bindings.ts), time formatting,
// device names and kinds, and presence (when each device was on, worked out from the scans).
import type {
  DayStat,
  Dashboard_Serialize as RawDashboard,
  Device_Serialize as Device,
  Nearby,
  OpenPort,
} from './bindings';

export type { DayStat, Device, Nearby, OpenPort };
// The generated types allow null for every number (Rust's f64 can be NaN). These times and figures are never
// NaN, so the dashboard uses plain numbers for them.
export interface HealthPoint {
  t: number;
  routerMs: number | null;
  internetMs: number | null;
}
export interface Outage {
  start: number;
  end: number;
  what: string;
  ongoing: boolean;
}
export interface Health {
  points: HealthPoint[];
  outages: Outage[];
  internetUptime: number | null;
  routerUptime: number | null;
  internetTypicalMs: number | null;
  routerTypicalMs: number | null;
  lastCheck: number | null;
}
export interface Alert {
  id: number;
  t: number;
  kind: string;
  mac: string | null;
  title: string;
  body: string;
  dismissed: boolean;
}
export interface IpSpan {
  ip: string;
  first: number;
  last: number;
}
export interface Wifi {
  state: string;
  homeSsid: string | null;
  /** Windows' name for the network this PC is on (the Wi-Fi's name on Wi-Fi). */
  connectedNetwork: string | null;
  nearby: Nearby[];
  history: { t: number; signal: number | null }[];
  checked: number | null;
}
export interface DnsServer {
  name: string;
  organization: string;
  country: string;
}
export interface Online {
  checked: number | null;
  error: string | null;
  publicIp: string | null;
  provider: string | null;
  location: string | null;
  changes: { t: number; ip: string; provider: string }[];
  /** Who really answered this PC's lookups; empty when that wasn't checked. */
  dnsServers: DnsServer[];
  /** The DNS service this PC is set to, or null when the check can't tell whose answers to expect. */
  dnsExpected: string | null;
  /** Who answered instead of dnsExpected. */
  dnsSkippedTo: string[];
}
export interface SpeedPoint {
  t: number;
  mbps: number;
  up: number | null;
  ping: number | null;
  jitter: number | null;
  server: string | null;
  url: string | null;
}
export interface Settings {
  scanMinutes: number;
  wifiListen: boolean;
  notifyNew: boolean;
  notifySecurity: boolean;
  notifyWatched: boolean;
  onlineChecks: boolean;
  speedTest: boolean;
  speedHour: number;
  speedDays: number;
  updateCheck: boolean;
}
export type Dashboard = Omit<
  RawDashboard,
  'health' | 'alerts' | 'wifi' | 'online' | 'speed' | 'settings' | 'speedStarted'
> & { speedStarted?: number | null } & {
  health: Health;
  alerts: Alert[];
  wifi: Wifi;
  online: Online;
  speed: SpeedPoint[];
  settings: Settings;
};
/** Words for a Wi-Fi signal percentage, as Windows shows it. */
export const signalWord = (v: number) => (v >= 80 ? 'Excellent' : v >= 60 ? 'Good' : v >= 40 ? 'Fair' : 'Weak');

export const MIN = 60_000;
export const HOUR = 60 * MIN;
export const DAY = 24 * HOUR;
/** Longer than this between scans means the PC was off or asleep: no joins or leaves are invented across it.
 *  Follows the scan interval in Settings (same rule as gap_ms in src-tauri/src/store/mod.rs). */
export const gapFor = (scanMinutes: number) => Math.max(40, Math.floor((scanMinutes * 3) / 2) + 10) * MIN;

/** A size as people read it: 0.4 MB, 3.6 MB, 12 MB. */
export const fmtMb = (bytes: number) => {
  const mb = bytes / 1_000_000;
  return `${mb < 10 ? mb.toFixed(1) : Math.round(mb)} MB`;
};

// ---------- time ----------
export const fmtTime = (t: number) => new Date(t).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
export const fmtHour = (h: number) => (h === 0 ? '12 AM' : h === 12 ? 'Noon' : `${h % 12} ${h < 12 ? 'AM' : 'PM'}`);
export const fmtDate = (t: number) => new Date(t).toLocaleDateString([], { month: 'short', day: 'numeric' });
export function fmtDay(t: number) {
  const d = new Date(t).toDateString();
  if (d === new Date().toDateString()) return 'Today';
  if (d === new Date(Date.now() - DAY).toDateString()) return 'Yesterday';
  return new Date(t).toLocaleDateString([], { weekday: 'long', month: 'short', day: 'numeric' });
}
export function ago(t: number) {
  const m = Math.round((Date.now() - t) / MIN);
  if (m < 1) return 'just now';
  if (m < 60) return `${m} min ago`;
  const h = Math.round(m / 60);
  if (h < 24) return `${h} h ago`;
  const d = Math.round(h / 24);
  return `${d} day${d === 1 ? '' : 's'} ago`;
}
export function dur(ms: number) {
  const m = Math.round(ms / MIN);
  if (m < 60) return `${m} min`;
  const h = Math.floor(m / 60);
  if (h < 24) return m % 60 ? `${h} h ${m % 60} min` : `${h} h`;
  const d = Math.floor(h / 24);
  return `${d} day${d > 1 ? 's' : ''}${h % 24 ? ` ${h % 24} h` : ''}`;
}
export const isNight = (t: number) => new Date(t).getHours() < 6;

// ---------- devices ----------
export type Kind =
  'computer' | 'phone' | 'tablet' | 'tv' | 'speaker' | 'thermo' | 'fan' | 'plug' | 'router' | 'unknown';

/** Phones and tablets often hide their real maker behind a made-up ("private") hardware address. */
export const isPrivateMac = (mac: string) => /^.[26AE]/i.test(mac);

export function kind(d: Device): [Kind, string] {
  const s = `${d.name ?? ''} ${d.vendor ?? ''} ${d.nickname ?? ''}`.toLowerCase();
  if (d.mac === 'THIS-PC') return ['computer', 'This PC'];
  if (/ipad|tablet|kindle/.test(s)) return ['tablet', 'Tablet'];
  if (/iphone|android|pixel|galaxy|phone/.test(s)) return ['phone', 'Phone'];
  if (/macbook|desktop-|laptop|imac|azurewave|compal|intel|dell|lenovo|asus|\bpc\b/.test(s))
    return ['computer', 'Computer'];
  if (/vizio|roku|\btv\b|fire|chromecast|lg elec/.test(s)) return ['tv', 'TV or streaming'];
  if (/ecobee|nest|thermostat/.test(s)) return ['thermo', 'Thermostat'];
  if (/levoit|purifier/.test(s)) return ['fan', 'Air purifier'];
  if (/sonos|bose|streamunlimited|echo|speaker|homepod/.test(s)) return ['speaker', 'Speaker'];
  if (/humax|dsldevice|router|gateway|arris|netgear/.test(s)) return ['router', 'Router'];
  if (/amazon/.test(s)) return ['speaker', 'Amazon device'];
  if (/ai-link|espressif|tuya|shenzhen|plug|smart/.test(s)) return ['plug', 'Smart gadget'];
  if (isPrivateMac(d.mac)) return ['phone', 'Phone or tablet'];
  return ['unknown', 'Unknown type'];
}

const VENDOR_NOISE =
  / (Technologies|Technology|Engineering GmbH|Co\.,? ?Ltd\.?|Network Technology|Information \(Kunshan\)|Inc\.?|Corporation|Corp\.?)/g;
export const shortVendor = (v: string) => v.replace(VENDOR_NOISE, '').trim();

export function label(d: Device) {
  if (d.nickname) return d.nickname;
  if (d.mac === 'THIS-PC') return 'This PC';
  if (d.name) return d.name;
  if (d.vendor) return `${shortVendor(d.vendor)} device`;
  return 'Unnamed device';
}

// ---------- presence ----------
/** A device started ("join") or stopped ("leave") answering scans. `was`: how long it had been away (join)
 *  or connected (leave), when the change before it is in the scan history. */
export interface FeedEvent {
  t: number;
  mac: string;
  type: 'new' | 'join' | 'leave';
  was?: number;
}

export interface Presence {
  scans: { t: number; macs: Set<string> }[];
  /** mac -> present at scan i (one missed scan is ignored, so napping phones don't flicker) */
  present: Map<string, boolean[]>;
  onlineNow: (mac: string) => boolean;
  /** Since when a device has been on without a break. `joined` is false when nobody saw it arrive: it was already on
   *  at the first scan, or at the first one after the PC was off. */
  onlineSince: (mac: string) => { t: number; joined: boolean } | null;
  events: FeedEvent[];
  counts: number[];
  /** Time between scans (Settings), and the longest gap still counted as continuous. */
  every: number;
  gap: number;
}

/** Stretches between from and to with no scans (the PC was off or asleep), so charts can show them as "no data"
 *  instead of letting every device look offline. */
export function offGaps(p: Presence, from: number, to: number): [number, number][] {
  const out: [number, number][] = [];
  for (let i = 1; i < p.scans.length; i++) {
    const a = p.scans[i - 1].t,
      b = p.scans[i].t;
    if (b - a >= p.gap && b > from && a < to) out.push([Math.max(a + p.every, from), Math.min(b, to)]);
  }
  const last = p.scans.at(-1)?.t;
  if (last != null && to - last >= p.gap) out.push([Math.max(last + p.every, from), to]);
  return out.filter(([a, z]) => z > a);
}

export function presence(data: Pick<Dashboard, 'scans' | 'devices' | 'settings'>): Presence {
  const every = (data.settings?.scanMinutes || 15) * MIN,
    GAP = gapFor(every / MIN);
  const scans = data.scans.map((s) => ({ t: s.t ?? 0, macs: new Set(s.macs) })).sort((a, b) => a.t - b.t);
  const n = scans.length;
  const present = new Map<string, boolean[]>();
  for (const d of data.devices) {
    present.set(
      d.mac,
      scans.map((s, i) => {
        if (s.macs.has(d.mac)) return true;
        const prev = scans[i - 1],
          next = scans[i + 1];
        // missed once but seen just before and after (or this is the latest scan): still here
        return !!(prev && prev.macs.has(d.mac) && s.t - prev.t < GAP && (!next || next.macs.has(d.mac)));
      }),
    );
  }
  const onlineNow = (mac: string) => n > 0 && !!present.get(mac)?.[n - 1];
  const onlineSince = (mac: string) => {
    const p = present.get(mac);
    if (!p || !p[n - 1]) return null;
    let i = n - 1;
    const watched = () => i > 0 && scans[i].t - scans[i - 1].t < GAP;
    while (watched() && p[i - 1]) i--;
    return { t: scans[i].t, joined: watched() };
  };
  const firstSeen = new Map(data.devices.map((d) => [d.mac, d.firstSeen ?? 0]));
  const events: FeedEvent[] = [];
  const lastChange = new Map<string, number>();
  for (let i = 1; i < n; i++) {
    if (scans[i].t - scans[i - 1].t >= GAP) continue;
    for (const [mac, p] of present) {
      const t = scans[i].t,
        prev = lastChange.get(mac);
      const was = prev != null ? t - prev : undefined;
      if (!p[i - 1] && p[i]) {
        events.push({ t, mac, type: firstSeen.get(mac) === t ? 'new' : 'join', was });
        lastChange.set(mac, t);
      }
      if (p[i - 1] && !p[i]) {
        events.push({ t, mac, type: 'leave', was });
        lastChange.set(mac, t);
      }
    }
  }
  events.sort((a, b) => b.t - a.t);
  const counts = scans.map((_, i) => {
    let c = 0;
    for (const p of present.values()) if (p[i]) c++;
    return c;
  });
  return { scans, present, onlineNow, onlineSince, events, counts, every, gap: GAP };
}

// ---------- one device ----------
export interface DeviceStats {
  /** Distinct days it was on the Wi-Fi in the last 7. */
  days: number;
  /** Time on the Wi-Fi in the last 7 days. */
  online: number;
  /** For each hour of the day: share (0-1) of days it was on at that hour, of the days the PC scanned then. */
  hours: number[];
  /** The usual stretch, for example "6 PM – 11 PM", or null. */
  usual: string | null;
}

export function deviceStats(mac: string, p: Presence): DeviceStats {
  const on = p.present.get(mac) ?? [];
  const daysOn = new Set<string>(),
    seen: Set<string>[] = Array.from({ length: 24 }, () => new Set()),
    scanned: Set<string>[] = Array.from({ length: 24 }, () => new Set());
  let online = 0;
  const weekStart = new Date(Date.now() - 6 * DAY);
  weekStart.setHours(0, 0, 0, 0);
  p.scans.forEach((s, i) => {
    if (s.t < weekStart.getTime()) return; // this week = today and the 6 days before
    const d = new Date(s.t),
      key = d.toDateString(),
      h = d.getHours();
    scanned[h].add(key);
    if (!on[i]) return;
    daysOn.add(key);
    seen[h].add(key);
    const next = p.scans[i + 1];
    online += next && next.t - s.t < p.gap ? Math.min(next.t - s.t, p.every) : p.every;
  });
  const hours = seen.map((s, h) => (scanned[h].size ? s.size / scanned[h].size : 0));
  // longest run of hours it is on at least half the days
  let best: [number, number] | null = null,
    start = -1;
  for (let h = 0; h <= 24; h++) {
    if (h < 24 && hours[h] >= 0.5) {
      if (start < 0) start = h;
    } else if (start >= 0) {
      if (!best || h - start > best[1] - best[0]) best = [start, h];
      start = -1;
    }
  }
  const usual = !best ? null : best[1] - best[0] >= 23 ? 'All day' : `${fmtHour(best[0])} – ${fmtHour(best[1] % 24)}`;
  return { days: daysOn.size, online, hours, usual };
}

/** For each of the last 7 days (oldest first): the share of that day's scans the device answered, or null when
 *  the PC made no scans that day. Drawn as the small bars in the device list. */
export function weekStrip(mac: string, p: Presence): (number | null)[] {
  const on = p.present.get(mac) ?? [];
  const start = new Date(Date.now() - 6 * DAY);
  start.setHours(0, 0, 0, 0);
  const scans = Array(7).fill(0),
    seen = Array(7).fill(0);
  p.scans.forEach((s, i) => {
    const day = Math.floor((s.t - start.getTime()) / DAY);
    if (day < 0 || day > 6) return;
    scans[day]++;
    if (on[i]) seen[day]++;
  });
  return scans.map((n, i) => (n ? seen[i] / n : null));
}

export const SECURITY = new Set([
  'router-changed',
  'router-spoof',
  'risky-ports',
  'unusual-time',
  'rogue-wifi',
  'dns-changed',
  'hosts-changed',
  'dns-leak',
  'isp-changed',
  'port-opened',
  'dhcp-rogue',
  'router-dns-changed',
]);

// ---------- theme ----------
/** "system" follows the Windows light/dark setting, live. */
export type ThemeChoice = 'system' | 'light' | 'dark';
const darkQuery = matchMedia('(prefers-color-scheme: dark)');
export const savedTheme = (): ThemeChoice => (localStorage.getItem('theme') as ThemeChoice | null) ?? 'system';
export function applyTheme(t: ThemeChoice) {
  localStorage.setItem('theme', t);
  document.documentElement.classList.toggle('dark', t === 'dark' || (t === 'system' && darkQuery.matches));
}
/** Re-applies when Windows switches between light and dark while "system" is chosen. */
darkQuery.addEventListener('change', () => {
  if (savedTheme() === 'system') applyTheme('system');
});
