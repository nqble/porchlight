// Development only: when the page runs in a normal browser (no Tauri), show a simulated week so the design can be
// checked. The devices come from ui/dev/fixture.json when you saved one from your own network (git ignores it),
// otherwise from the made-up home in sample-network.ts. Never included in the app build.
import type { ReleaseNotes } from './bindings';
import type { Dashboard } from './lib';
import { SAMPLE_DEVICES, SAMPLE_HOME as home } from './sample-network';

/** Devices that stay on all day in a home of your own (TVs, speakers, thermostats, printers, plugs, cameras). */
const ALWAYS_ON = /tv|speaker|sonos|thermostat|ecobee|printer|plug|camera|echo|THIS-PC/i;

async function loadDevices(): Promise<{ devices: Dashboard['devices']; always: Set<string> }> {
  const own = import.meta.glob<{ devices: Dashboard['devices'] }>('../../dev/fixture.json', { import: 'default' });
  const load = own['../../dev/fixture.json'];
  if (load) {
    const devices = (await load()).devices;
    return {
      devices,
      always: new Set(devices.filter((d) => ALWAYS_ON.test(`${d.name} ${d.vendor} ${d.mac}`)).map((d) => d.mac)),
    };
  }
  const devices = SAMPLE_DEVICES.map(({ alwaysOn: _, ...d }) => d);
  return { devices, always: new Set(SAMPLE_DEVICES.filter((d) => d.alwaysOn).map((d) => d.mac)) };
}

export const SAMPLE_NOTES: ReleaseNotes = {
  title: 'faster scans',
  intro: ['An example of what a release looks like.'],
  sections: [
    {
      kind: 'new',
      note: '',
      items: [
        '**Choose the hour of the speed test.** Every day, every 3 days or once a week.',
        '**A page per alert.**',
      ],
    },
    { kind: 'improved', note: '', items: ['**Clearer words** for the router check.'] },
    { kind: 'fixed', note: '', items: ['**A sleeping phone** no longer shows as gone after one missed scan.'] },
    {
      kind: 'performance',
      note: 'v1.1.0 vs v1.0.0',
      items: ['**Faster scans** on large networks: 2 s instead of 4 s.'],
    },
    { kind: 'hood', note: '', items: ['**Smaller files.** `settings.tsx` is split in two.'] },
  ],
};

export async function mockDashboard(): Promise<Dashboard> {
  const fx = await loadDevices();
  const always = fx.always;
  const now = Date.now(),
    Q = 15 * 60_000;
  let seed = 7;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const scans: Dashboard['scans'] = [];
  for (let t = now - 7 * 864e5; t <= now; t += Q) {
    const h = new Date(t).getHours(),
      d = new Date(t).getDate();
    if (h >= 2 && h < 8 && d % 2 === 0) continue; // PC off some nights
    const pr = h >= 15 && h <= 23 ? 0.8 : h < 6 ? 0.12 : 0.4;
    scans.push({ t, macs: fx.devices.filter((x) => always.has(x.mac) || rnd() < pr).map((x) => x.mac) });
  }
  const devices = fx.devices.map((d, i) => ({
    ...d,
    firstSeen: i === 3 ? now - 3 * 36e5 : now - 7 * 864e5,
    lastSeen: now,
    isNew: i === 3,
    nickname: null,
    watch: i === 1,
    ports:
      i === 5
        ? [
            { port: 23, service: 'Telnet remote login', risky: true, note: 'Old, unencrypted remote control.' },
            { port: 80, service: 'Web page', risky: false, note: 'A settings page with a login.' },
          ]
        : i === 0
          ? []
          : null,
    portsChecked: i === 5 || i === 0 ? now - 2 * 864e5 : null,
  }));
  // a minute-by-minute health history with one short outage
  const points = [];
  for (let t = now - 864e5; t <= now; t += 5 * 60_000) {
    const down = t > now - 9 * 36e5 && t < now - 9 * 36e5 + 20 * 60_000;
    points.push({
      t,
      routerMs: 2 + rnd() * 4,
      internetMs: down ? null : 14 + rnd() * 10 + (new Date(t).getHours() === 20 ? 30 : 0),
    });
  }
  const outages = [
    { start: now - 9 * 36e5, end: now - 9 * 36e5 + 20 * 60_000, what: 'internet', ongoing: false },
    { start: now - 3 * 864e5, end: now - 3 * 864e5 + 6 * 60_000, what: 'router', ongoing: false },
  ];
  const daily = Array.from({ length: 40 }, (_, i) => {
    const d = new Date(now - (39 - i) * 864e5);
    return {
      day: `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`,
      devices: 14 + Math.round(rnd() * 6),
      newDevices: rnd() < 0.08 ? 1 : 0,
      peak: 12,
      internetDownMin: rnd() < 0.12 ? Math.round(rnd() * 25) : 0,
      internetMs: 18,
    };
  });
  const alerts = [
    {
      id: 1,
      t: now - 2 * 36e5,
      kind: 'risky-ports',
      mac: fx.devices[5].mac,
      title: `${fx.devices[5].name ?? 'A device'} has a risky service open`,
      body: 'It has Telnet remote login open. Attackers look for this on home networks.',
      dismissed: false,
    },
  ];
  return {
    wifi: {
      state: 'ok',
      homeSsid: home.ssid,
      connectedNetwork: home.ssid,
      checked: now,
      nearby: [
        {
          ssid: home.ssid,
          bssid: home.routerBssid5,
          auth: 'WPA2-Personal',
          signal: 74,
          band: '5 GHz',
          channel: 36,
          home: true,
          suspicious: false,
        },
        {
          ssid: home.ssid,
          bssid: home.routerBssid24,
          auth: 'WPA2-Personal',
          signal: 88,
          band: '2.4 GHz',
          channel: 6,
          home: true,
          suspicious: false,
        },
        {
          ssid: 'NETGEAR42',
          bssid: 'A0:40:A0:11:22:33',
          auth: 'WPA2-Personal',
          signal: 41,
          band: '2.4 GHz',
          channel: 6,
          home: false,
          suspicious: false,
        },
        {
          ssid: 'xfinitywifi',
          bssid: 'B2:11:22:33:44:55',
          auth: 'Open',
          signal: 22,
          band: '2.4 GHz',
          channel: 11,
          home: false,
          suspicious: false,
        },
        {
          ssid: '',
          bssid: 'C0:11:22:33:44:55',
          auth: 'WPA2-Personal',
          signal: 18,
          band: '5 GHz',
          channel: 149,
          home: false,
          suspicious: false,
        },
      ],
      history: Array.from({ length: 7 * 96 }, (_, i) => ({
        t: now - (7 * 96 - i) * 15 * 60_000,
        signal: i % 50 < 4 ? null : 80 + Math.round(Math.sin(i / 9) * 6 + rnd() * 4),
      })),
    },
    dns: ['9.9.9.9 (Quad9)'],
    hostsEntries: 0,
    upnp: {
      state: 'ok',
      checked: now - 10 * 60e3,
      error: null,
      maps: [
        {
          externalPort: 3478,
          protocol: 'UDP',
          internalClient: '192.168.1.112',
          internalPort: 3478,
          description: 'Zoom',
          enabled: true,
          leaseSeconds: 3600,
        },
      ],
    },
    dhcp: {
      state: 'ok',
      checked: now - 25 * 60e3,
      error: null,
      servers: [home.router],
      dns: [`${home.router} (router)`],
      pcServer: home.router,
      accepted: [] as string[],
    },
    online: {
      checked: now - 3 * 36e5,
      error: null,
      publicIp: home.publicIp,
      provider: home.provider,
      location: home.location,
      changes: [
        { t: now - 2 * 864e5, ip: home.publicIp, provider: home.provider },
        { t: now - 40 * 864e5, ip: home.oldPublicIp, provider: home.provider },
      ],
      dnsServers: [{ name: 'dns9.quad9.net', organization: 'Quad9', country: 'USA' }],
      dnsExpected: 'Quad9',
      dnsSkippedTo: [] as string[],
    },
    speed: Array.from({ length: 9 }, (_, i) => ({
      t: now - (8 - i) * 7 * 864e5,
      mbps: 290 + Math.round(Math.sin(i) * 25) - (i === 5 ? 120 : 0),
      up: 240 + Math.round(Math.cos(i) * 18) - (i === 5 ? 60 : 0),
      ping: 12 + (i % 3),
      jitter: 0.6,
      server: 'Example Fiber, Springfield',
      url: null,
    })),
    settings: {
      scanMinutes: 15,
      wifiListen: true,
      notifyNew: true,
      notifySecurity: true,
      notifyWatched: true,
      onlineChecks: true,
      speedTest: true,
      speedHour: 2,
      speedDays: 1,
      updateCheck: true,
    },
    slowestScanMinutes: 15,
    version: '1.0.0',
    // ?update=1 shows a newer version waiting, as after the daily update check found one
    update: new URLSearchParams(location.search).has('update') ? { version: '1.1.0', notes: SAMPLE_NOTES } : null,
    // ?notes=1 opens with the release notes, as after an update
    notesDue: new URLSearchParams(location.search).has('notes'),
    status: { generated: now, network: '192.168.1.0/24', router: home.router, myIp: '192.168.1.20', scanError: null },
    devices,
    scans,
    alerts,
    daily,
    autostart: true,
    scanning: false,
    health: {
      points,
      outages,
      internetUptime: 99.6,
      routerUptime: 99.9,
      internetTypicalMs: 19,
      routerTypicalMs: 3,
      lastCheck: now,
    },
  } as Dashboard;
}
