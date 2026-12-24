// Shared types and helpers for the window: the dashboard's data shapes (from bindings.ts), time formatting,
// and device names and kinds. When each device was on is worked out in presence.ts.
import { MIN, midnight } from './days.ts';
import type {
  DayStat,
  Dashboard_Serialize as RawDashboard,
  Device_Serialize as Device,
  Nearby,
  OpenPort,
} from './bindings';

export type { DayStat, Device, Nearby, OpenPort };
export { DAY, HOUR, MIN, fmtHour } from './days.ts';
export * from './presence.ts';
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

/** A size as people read it: 0.4 MB, 3.6 MB, 12 MB. */
export const fmtMb = (bytes: number) => {
  const mb = bytes / 1_000_000;
  return `${mb < 10 ? mb.toFixed(1) : Math.round(mb)} MB`;
};

// ---------- time ----------
export const fmtTime = (t: number) => new Date(t).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
export const fmtDate = (t: number) => new Date(t).toLocaleDateString([], { month: 'short', day: 'numeric' });
export function fmtDay(t: number) {
  const d = new Date(t).toDateString();
  if (d === new Date().toDateString()) return 'Today';
  if (d === new Date(midnight(Date.now(), -1)).toDateString()) return 'Yesterday';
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
