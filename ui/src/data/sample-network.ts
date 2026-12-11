// A made-up home network for the browser preview (`npm run vite`, see docs/DEBUGGING.md). Every name, address and
// hardware address here is invented: the makers' prefixes are real (so the maker column fills in), the rest is not.
// To preview with the network your own PC is connected to instead, save a dump of it as ui/dev/fixture.json
// (git ignores that folder, so your own network never lands in the repository).
import type { Dashboard } from './lib';

type SampleDevice = Dashboard['devices'][number] & { alwaysOn?: boolean };

const device = (mac: string, ip: string, name: string | null, vendor: string, alwaysOn = false): SampleDevice => ({
  mac,
  ip,
  name,
  vendor,
  nickname: null,
  firstSeen: 0,
  lastSeen: 0,
  seenCount: 1,
  isNew: false,
  watch: false,
  ports: null,
  portsChecked: null,
  alwaysOn,
});

/** The order matters to the preview: [1] is watched, [3] is new today, [5] has a risky service open. */
export const SAMPLE_DEVICES: SampleDevice[] = [
  device('THIS-PC', '192.168.1.20', 'This PC', 'Intel', true),
  device('F0:18:98:4A:21:07', '192.168.1.31', 'Sams-iPhone', 'Apple'),
  device('44:61:32:9C:0E:52', '192.168.1.40', 'Hallway-Thermostat', 'ecobee', true),
  device('F4:F5:D8:73:B2:19', '192.168.1.57', 'Pixel-8', 'Google'),
  device('5C:AA:FD:3E:66:A1', '192.168.1.62', 'Kitchen-Speaker', 'Sonos', true),
  device('50:C7:BF:08:D4:3C', '192.168.1.71', 'Garage-Camera', 'TP-Link', true),
  device('B0:A7:37:5D:90:E8', '192.168.1.83', 'Living-Room-TV', 'Roku', true),
  device('3C:52:82:61:F7:2B', '192.168.1.90', 'Office-Printer', 'HP', true),
  device('68:54:FD:12:8A:C6', '192.168.1.104', 'Echo-Dot', 'Amazon Technologies', true),
  device('98:B6:E9:2F:41:D0', '192.168.1.112', 'Switch', 'Nintendo'),
  device('8C:79:F5:B6:03:7E', '192.168.1.125', 'Galaxy-Tab', 'Samsung Electronics'),
  device('A4:83:E7:59:C2:14', '192.168.1.133', 'MacBook-Air', 'Apple'),
  device('D8:1F:12:44:9B:6A', '192.168.1.141', null, 'Tuya Smart'),
];

/** The sample home's Wi-Fi, router and internet line. */
export const SAMPLE_HOME = {
  ssid: 'Maple Street',
  router: '192.168.1.1',
  routerBssid5: 'C4:6E:1F:00:A1:B5',
  routerBssid24: 'C4:6E:1F:00:A1:B4',
  publicIp: '203.0.113.42',
  oldPublicIp: '203.0.113.17',
  provider: 'Example Fiber',
  location: 'Springfield',
};
