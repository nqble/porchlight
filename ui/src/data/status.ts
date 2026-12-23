// What the window says about the home at a glance: the network's name, the open security alerts and the new
// devices waiting for an answer. The title bar (components/titlebar.tsx), the Simple view (sections/simple.tsx)
// and the Advanced view (sections/advanced.tsx) all read from here so they never disagree.
import { DAY, SECURITY, type Alert, type Dashboard, type Device } from './lib';

/** The network this PC is on, by the name Windows gives it (the Wi-Fi's name on Wi-Fi), else the home Wi-Fi chosen
 *  in Settings, else a plain stand-in. */
export const netName = (data: Dashboard) => data.wifi.connectedNetwork ?? data.wifi.homeSsid ?? 'your network';

/** The device at an address. Devices keep their last address, so the one seen most recently is the one there now. */
export const deviceAt = (data: Dashboard, ip: string): Device | undefined =>
  data.devices.filter((d) => d.ip === ip).sort((a, b) => (b.lastSeen ?? 0) - (a.lastSeen ?? 0))[0];

/** Security alerts from the last week that nobody has answered yet. */
export const openAlerts = (data: Dashboard): Alert[] =>
  data.alerts.filter((a) => SECURITY.has(a.kind) && !a.dismissed && a.t > Date.now() - 7 * DAY);

/** Devices that joined for the first time this week and are not marked as known. */
export const newDevices = (data: Dashboard): Device[] => data.devices.filter((d) => d.isNew);

/** How many things need a decision: each open alert and each new device. */
export const needsLook = (data: Dashboard) => openAlerts(data).length + newDevices(data).length;

export const thingsText = (n: number) => `${n} thing${n === 1 ? '' : 's'} need${n === 1 ? 's' : ''} a look`;

/** Whether an alert of one of these kinds is open (unanswered, from the last week). */
export const alertOpen = (data: Dashboard, kinds: string[]) => openAlerts(data).some((a) => kinds.includes(a.kind));

/** Who answers this PC's DNS lookups: the headline, and whether the DNS it is set to is being skipped. */
export function dnsAnswer(data: Dashboard): { state: 'unchecked' | 'ok' | 'skipped'; text: string } {
  const { dnsServers, dnsExpected, dnsSkippedTo } = data.online;
  if (!dnsServers.length) return { state: 'unchecked', text: 'DNS lookups not checked' };
  if (dnsSkippedTo.length) return { state: 'skipped', text: `Some lookups skip ${dnsExpected}` };
  const who = [...new Set(dnsServers.map((d) => d.organization || d.name).filter(Boolean))].join(', ');
  return { state: 'ok', text: `Your lookups are answered by ${who || 'an unknown server'}` };
}
