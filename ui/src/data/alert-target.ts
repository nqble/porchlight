// Where "What to do" on an alert leads (sections/simple.tsx). No imports that need a browser, so ui/tests/ can run it.
import type { Page } from '../sections/advanced';

/** The Advanced page that explains an alert, when it is not about one device. */
const PAGE_FOR: Record<string, Page> = {
  'router-changed': 'router',
  'router-spoof': 'router',
  'port-opened': 'router',
  'dhcp-rogue': 'router',
  'router-dns-changed': 'router',
  'rogue-wifi': 'wifi',
  'dns-changed': 'internet',
  'dns-leak': 'internet',
  'hosts-changed': 'internet',
  'isp-changed': 'internet',
};

/** The device an alert is about, or the page that shows what it is about when that isn't in the device list: a Wi-Fi
 *  transmitter, an address nobody knows, a device forgotten since. */
export function alertTarget(
  alert: { kind: string; mac: string | null },
  devices: { mac: string }[],
): { mac: string } | { page: Page } {
  const { mac } = alert;
  if (mac && devices.some((d) => d.mac === mac)) return { mac };
  return { page: PAGE_FOR[alert.kind] ?? 'alerts' };
}
