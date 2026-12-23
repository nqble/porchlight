// The Advanced view's Alerts page: a failed scan, the open security alerts and the new devices waiting for an
// answer (the same things the Simple view lists), then the alerts of the last month.
import { useDismiss, useMarkKnown } from '../data/api';
import { Help } from '../components/help';
import { Icon } from '../components/icons';
import { Banner, card, SectionHead } from '../components/ui';
import { DAY, SECURITY, fmtDay, fmtTime, kind, label, type Alert, type Dashboard, type Device } from '../data/lib';
import { newDevices, openAlerts } from '../data/status';

/** How far back the list of earlier alerts goes. */
const HISTORY = 30 * DAY;

export function AlertsPage({ data, onOpen }: { data: Dashboard; onOpen: (mac: string) => void }) {
  const open = openAlerts(data);
  const fresh = newDevices(data);
  const err = data.status.scanError;
  const openIds = new Set(open.map((a) => a.id));
  const earlier = data.alerts.filter((a) => !openIds.has(a.id) && a.t > Date.now() - HISTORY);
  return (
    <>
      {err && (
        <Banner tone="bad" icon="warn" help="scan-failed" title="The last scan didn't work">
          {err} The next scan tries again automatically.
        </Banner>
      )}
      {open.map((a) => (
        <AlertBanner key={a.id} a={a} devices={data.devices} onOpen={onOpen} />
      ))}
      {fresh.length > 0 && <NewDevices fresh={fresh} onOpen={onOpen} />}
      {!err && !open.length && !fresh.length && (
        <Banner tone="good" icon="ok" title="Nothing needs a look">
          You'll get a notification if something changes.
        </Banner>
      )}
      <SectionHead title="Last 30 days" />
      <ul class={`${card} divide-y divide-gray-100 dark:divide-neutral-800`}>
        {earlier.length ? (
          earlier.map((a) => (
            <li key={a.id} class="flex items-start gap-3 px-5 py-3 text-sm">
              <span class="num w-36 shrink-0 text-xs leading-5 text-gray-500 dark:text-neutral-400">
                {fmtDay(a.t)}, {fmtTime(a.t)}
              </span>
              <span class="min-w-0">
                <span class="flex items-center gap-2 font-medium">
                  {a.title}
                  {SECURITY.has(a.kind) && <Help topic={a.kind} about={a.title} />}
                </span>
                <span class="selectable block text-xs text-gray-500 dark:text-neutral-400">{a.body}</span>
              </span>
            </li>
          ))
        ) : (
          <li class="px-5 py-10 text-center text-sm text-gray-500 dark:text-neutral-400">No earlier alerts.</li>
        )}
      </ul>
    </>
  );
}

function AlertBanner({ a, devices, onOpen }: { a: Alert; devices: Device[]; onOpen: (mac: string) => void }) {
  const dismiss = useDismiss();
  const dev = a.mac ? devices.find((d) => d.mac === a.mac) : undefined;
  return (
    <Banner tone="bad" icon="shield" help={a.kind} title={a.title}>
      <span class="selectable">{a.body}</span>
      <span class="mt-3 flex flex-wrap items-center gap-2">
        {dev && (
          <button
            class="rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-white"
            onClick={() => onOpen(dev.mac)}
          >
            See {label(dev)}
          </button>
        )}
        <button
          class={
            dev
              ? 'rounded-md bg-white px-2.5 py-1 text-xs font-medium text-gray-800 ring-1 ring-rose-200 hover:bg-rose-50 dark:bg-neutral-900 dark:text-neutral-100 dark:ring-rose-900/60 dark:hover:bg-neutral-800'
              : 'rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-white'
          }
          onClick={() => dismiss.mutate(a.id)}
        >
          Got it
        </button>
        <span class="text-xs text-gray-500 dark:text-neutral-400">
          {fmtDay(a.t)}, {fmtTime(a.t)}
        </span>
      </span>
    </Banner>
  );
}

function NewDevices({ fresh, onOpen }: { fresh: Device[]; onOpen: (mac: string) => void }) {
  const known = useMarkKnown();
  return (
    <Banner
      tone="warn"
      icon="warn"
      help="new-device"
      title={`${fresh.length} new device${fresh.length > 1 ? 's' : ''} joined this week`}
    >
      <span>Check that you know {fresh.length > 1 ? 'them' : 'it'}. If not, change your Wi-Fi password.</span>
      <ul class="mt-3 flex flex-wrap gap-2">
        {fresh.map((d) => (
          <li
            key={d.mac}
            class="inline-flex items-center gap-2 rounded-lg bg-white/70 py-1 pr-1 pl-3 text-sm text-gray-800 ring-1 ring-amber-200 dark:bg-neutral-900/60 dark:text-neutral-100 dark:ring-amber-900/60"
          >
            <Icon name={kind(d)[0]} class="size-4 text-gray-500 dark:text-neutral-400" />
            <button class="font-medium hover:underline" onClick={() => onOpen(d.mac)}>
              {label(d)}
            </button>
            <span class="text-xs text-gray-500 dark:text-neutral-400">
              {fmtDay(d.firstSeen ?? 0)}, {fmtTime(d.firstSeen ?? 0)}
            </span>
            <button
              class="rounded-md bg-gray-900 px-2.5 py-1 text-xs font-medium text-white transition-colors hover:bg-gray-700 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-white"
              onClick={() => known.mutate(d.mac)}
            >
              That's mine
            </button>
          </li>
        ))}
      </ul>
    </Banner>
  );
}
