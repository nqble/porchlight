// The Devices page: every device with search and filters, each row with its week of presence, and the "devices
// not seen for 30 days" list. The comings-and-goings feed lives in activity.tsx.
import { useEffect, useRef, useState } from 'preact/hooks';
import { useExport, useForget, useMarkKnown, useRename } from '../data/api';
import { Icon } from '../components/icons';
import {
  DAY,
  ago,
  dur,
  fmtDate,
  kind,
  label,
  shortVendor,
  weekStrip,
  type Dashboard,
  type Device,
  type Presence,
} from '../data/lib';
import { card, inTauri, PageHead, SectionHead } from '../components/ui';

type Filter = 'all' | 'online' | 'new' | 'followed';

export function OldDevices({ devices, onOpen }: { devices: Device[]; onOpen: (mac: string) => void }) {
  const forget = useForget();
  const old = devices.filter((d) => d.mac !== 'THIS-PC' && (d.lastSeen ?? 0) < Date.now() - 30 * DAY);
  if (!old.length) return null;
  return (
    <section class="mb-8">
      <SectionHead
        title="Not seen for over a month"
        note="Forget the ones that won't come back; if one does, it shows as new"
      />
      <ul class={`${card} divide-y divide-gray-100 dark:divide-neutral-800`}>
        {old.map((d) => (
          <li key={d.mac} class="flex items-center gap-3 px-5 py-2.5 text-sm">
            <Icon name={kind(d)[0]} class="size-4 text-gray-500 dark:text-neutral-400" />
            <button class="min-w-0 flex-1 truncate text-left font-medium hover:underline" onClick={() => onOpen(d.mac)}>
              {label(d)}
            </button>
            <span class="text-xs text-gray-500 dark:text-neutral-400">Last seen {fmtDate(d.lastSeen ?? 0)}</span>
            <button
              class="rounded-md px-2 py-1 text-xs font-medium text-gray-500 hover:bg-rose-50 hover:text-rose-700 dark:text-neutral-400 dark:hover:bg-rose-950/40 dark:hover:text-rose-300"
              disabled={forget.isPending}
              onClick={() => forget.mutate(d.mac)}
            >
              Forget
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

const FILTERS: [Filter, string][] = [
  ['all', 'All'],
  ['online', 'Online'],
  ['new', 'New'],
  ['followed', 'Followed'],
];

/** The Devices page: search, filter chips and one row per device with its week of presence. */
export function Devices({
  data,
  online,
  p,
  now,
  onOpen,
}: {
  data: Dashboard;
  online: Device[];
  p: Presence;
  now: number;
  onOpen: (mac: string) => void;
}) {
  const devices = data.devices;
  const exp = useExport();
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<Filter>(() => {
    const f = localStorage.getItem('filter');
    return FILTERS.find(([x]) => x === f)?.[0] ?? 'all';
  });
  const pick = (f: Filter) => {
    setFilter(f);
    localStorage.setItem('filter', f);
  };
  const sets: Record<Filter, Device[]> = {
    all: devices,
    online,
    new: devices.filter((d) => d.isNew),
    followed: devices.filter((d) => d.watch),
  };
  const q = query.trim().toLowerCase();
  const list = sets[filter]
    .filter((d) => !q || `${label(d)} ${d.name ?? ''} ${d.vendor ?? ''} ${d.ip} ${d.mac}`.toLowerCase().includes(q))
    .slice()
    .sort(
      (a, b) =>
        Number(p.onlineNow(b.mac)) - Number(p.onlineNow(a.mac)) ||
        Number(b.isNew) - Number(a.isNew) ||
        label(a).localeCompare(label(b)),
    );
  const counts = new Map<string, number>();
  devices.forEach((d) => counts.set(label(d), (counts.get(label(d)) ?? 0) + 1));
  const dups = new Set([...counts].filter(([, n]) => n > 1).map(([l]) => l));
  return (
    <>
      <PageHead title="Devices" sub={`${devices.length} seen · ${online.length} online`}>
        <button
          class="inline-flex h-8 items-center gap-1.5 rounded-md border border-gray-200 bg-white px-3 text-[13px] transition-colors hover:bg-gray-50 disabled:opacity-60 dark:border-neutral-700 dark:bg-neutral-900 dark:hover:bg-neutral-800"
          disabled={exp.isPending || !inTauri}
          onClick={() => exp.mutate()}
        >
          <Icon name="download" class="size-[15px]" />
          Export
        </button>
      </PageHead>
      <div class="mb-3 flex flex-wrap items-center gap-2">
        <label class="flex w-72 items-center gap-2 rounded-md border border-gray-200 bg-white px-2.5 py-1.5 text-gray-400 focus-within:border-brand-500 focus-within:ring-2 focus-within:ring-brand-500/20 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-500">
          <Icon name="search" class="size-[15px] shrink-0" />
          <input
            type="search"
            value={query}
            onInput={(e) => setQuery((e.target as HTMLInputElement).value)}
            placeholder="Search name, maker or address"
            aria-label="Search devices"
            class="min-w-0 flex-1 bg-transparent text-[13px] text-gray-900 outline-none placeholder:text-gray-400 dark:text-neutral-100 dark:placeholder:text-neutral-500"
          />
        </label>
        <div class="flex gap-1.5" role="group" aria-label="Show devices">
          {FILTERS.map(([f, name]) => (
            <button
              aria-pressed={filter === f}
              onClick={() => pick(f)}
              class={`rounded-full border px-2.5 py-0.5 text-[12.5px] transition-colors ${filter === f ? 'border-gray-900 bg-gray-900 text-white dark:border-neutral-100 dark:bg-neutral-100 dark:text-neutral-900' : 'border-gray-200 bg-white text-gray-500 hover:text-gray-800 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-400 dark:hover:text-neutral-100'}`}
            >
              {name} <span class="num">{sets[f].length}</span>
            </button>
          ))}
        </div>
      </div>
      <div class={`${card} mb-8 overflow-hidden`}>
        <table class="w-full border-collapse text-sm">
          <thead>
            <tr class="border-b border-gray-200 text-left text-[11.5px] font-semibold tracking-wider text-gray-500 uppercase dark:border-neutral-800 dark:text-neutral-400">
              <th class="px-4 py-2.5 font-semibold">Device</th>
              <th class="px-4 py-2.5 font-semibold">Status</th>
              <th class="px-4 py-2.5 font-semibold max-[1000px]:hidden">This week</th>
              <th class="px-4 py-2.5 font-semibold max-[1100px]:hidden">Address</th>
              <th class="px-4 py-2.5 font-semibold max-[1000px]:hidden">First seen</th>
              <th class="w-8">
                <span class="sr-only">Details</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {list.length ? (
              list.map((d) => <Row key={d.mac} d={d} p={p} now={now} dup={dups.has(label(d))} onOpen={onOpen} />)
            ) : (
              <tr>
                <td colSpan={6} class="px-4 py-12 text-center text-gray-500 dark:text-neutral-400">
                  {q
                    ? 'No device matches that search.'
                    : filter === 'new'
                      ? 'No new devices this week.'
                      : 'No devices to show.'}
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
      <OldDevices devices={devices} onOpen={onOpen} />
    </>
  );
}

/** Seven small bars, one per day: how much of the day the device was on the Wi-Fi. */
function Week({ days }: { days: (number | null)[] }) {
  return (
    <span class="inline-flex h-4 items-end gap-0.5" aria-label="On the Wi-Fi in the last 7 days">
      {days.map((v) =>
        v ? (
          <i class="w-[7px] rounded-sm bg-brand-500 dark:bg-brand-400" style={{ height: `${4 + v * 12}px` }} />
        ) : (
          <i class={`h-[3px] w-[7px] rounded-sm ${v == null ? 'hatch' : 'bg-gray-200 dark:bg-neutral-700'}`} />
        ),
      )}
    </span>
  );
}

export function Row({
  d,
  p,
  now,
  dup,
  onOpen,
}: {
  d: Device;
  p: Presence;
  now: number;
  dup: boolean;
  onOpen: (mac: string) => void;
}) {
  const [k, typeName] = kind(d);
  const on = p.onlineNow(d.mac),
    since = p.onlineSince(d.mac);
  const [editing, setEditing] = useState(false);
  const rename = useRename();
  const known = useMarkKnown();
  const input = useRef<HTMLInputElement>(null);
  const open = useRef(false);
  useEffect(() => {
    open.current = editing;
    if (editing) input.current?.select();
  }, [editing]);
  // Enter and Escape remove the field, which makes it lose focus: only the first of these counts
  const finish = (name: string | null) => {
    if (!open.current) return;
    open.current = false;
    if (name !== null && name !== label(d)) rename.mutate({ mac: d.mac, name: name || null });
    setEditing(false);
  };
  const meta = [typeName, d.nickname ? d.name : d.vendor && d.mac !== 'THIS-PC' ? shortVendor(d.vendor) : null]
    .filter(Boolean)
    .join(' · ');
  return (
    <tr
      class="group cursor-pointer border-b border-gray-100 transition-colors last:border-0 hover:bg-gray-50/80 dark:border-neutral-800/70 dark:hover:bg-neutral-800/40"
      onClick={(e) => {
        if (!editing && !(e.target as HTMLElement).closest('button,input,a')) onOpen(d.mac);
      }}
    >
      <td class="px-4 py-2.5">
        <div class="flex items-center gap-3">
          <div class="grid size-9 shrink-0 place-items-center rounded-lg bg-gray-100 text-gray-500 dark:bg-neutral-800 dark:text-neutral-400">
            <Icon name={k} class="size-[18px]" />
          </div>
          <div class="min-w-0">
            {editing ? (
              <input
                ref={input}
                defaultValue={label(d)}
                aria-label="Device name"
                class="w-56 rounded-md border border-brand-500 bg-white px-2 py-0.5 text-sm font-semibold outline-none ring-2 ring-brand-500/20 dark:bg-neutral-950"
                onKeyDown={(e) => {
                  if (e.key === 'Enter') finish(e.currentTarget.value.trim());
                  if (e.key === 'Escape') finish(null);
                }}
                onBlur={(e) => finish(e.currentTarget.value.trim())}
              />
            ) : (
              <div class="flex items-center gap-1.5 font-semibold">
                <span class="truncate">{label(d)}</span>
                {dup && (
                  <span
                    class="num font-normal text-gray-500 dark:text-neutral-400"
                    title="Several devices share this name. Rename it so you can tell them apart."
                  >
                    .{d.ip.split('.').pop()}
                  </span>
                )}
                {d.isNew && (
                  <span class="rounded-full bg-amber-50 px-[7px] py-px text-[11px] font-bold text-amber-700 dark:bg-amber-500/10 dark:text-amber-300">
                    New
                  </span>
                )}
                {d.ports?.some((o) => o.risky) && (
                  <span
                    class="inline-flex items-center gap-0.5 rounded bg-rose-50 px-1.5 py-px text-[10px] font-semibold text-rose-700 dark:bg-rose-950 dark:text-rose-300"
                    title="Has a risky service open"
                  >
                    <Icon name="warn" class="size-3" />
                    Risky service
                  </span>
                )}
                {d.watch && (
                  <span class="text-gray-500 dark:text-neutral-400" title="You get a notification when it joins">
                    <Icon name="bell" class="size-3.5" />
                  </span>
                )}
                {d.mac !== 'THIS-PC' && (
                  <button
                    class="rounded p-0.5 text-gray-500 dark:text-neutral-400 opacity-0 transition-opacity group-hover:opacity-100 hover:text-gray-700 focus-visible:opacity-100 dark:hover:text-neutral-200"
                    aria-label={`Rename ${label(d)}`}
                    title="Rename"
                    onClick={() => setEditing(true)}
                  >
                    <Icon name="pencil" class="size-3.5" />
                  </button>
                )}
                {d.isNew && (
                  <button
                    class="ml-1 rounded-md px-1.5 py-0.5 text-xs font-medium text-brand-700 opacity-0 transition-opacity group-hover:opacity-100 hover:bg-brand-50 focus-visible:opacity-100 dark:text-brand-300 dark:hover:bg-brand-950"
                    onClick={() => known.mutate(d.mac)}
                  >
                    That's mine
                  </button>
                )}
              </div>
            )}
            <div class="truncate text-xs text-gray-500 dark:text-neutral-400">{meta}</div>
          </div>
        </div>
      </td>
      <td class="px-4 py-2.5 whitespace-nowrap">
        {on ? (
          <span class="inline-flex items-center gap-1.5 text-[13px]">
            <i class="size-2 rounded-full bg-good" />
            Online
            {since?.joined && (
              <span class="text-gray-500 dark:text-neutral-400">
                · {now - since.t < p.every ? 'just joined' : dur(now - since.t)}
              </span>
            )}
          </span>
        ) : (
          <span class="inline-flex items-center gap-1.5 text-[13px] text-gray-500 dark:text-neutral-400">
            <i class="size-2 rounded-full bg-gray-300 dark:bg-neutral-700" />
            Last seen {ago(d.lastSeen ?? 0)}
          </span>
        )}
      </td>
      <td class="px-4 py-2.5 max-[1000px]:hidden">
        <Week days={weekStrip(d.mac, p)} />
      </td>
      <td class="num selectable px-4 py-2.5 font-mono text-xs leading-snug text-gray-500 max-[1100px]:hidden dark:text-neutral-400">
        <span class="block">{d.ip}</span>
        {d.mac !== 'THIS-PC' && <span class="block">{d.mac}</span>}
      </td>
      <td class="num px-4 py-2.5 text-[13px] text-gray-500 max-[1000px]:hidden dark:text-neutral-400">
        {fmtDate(d.firstSeen ?? 0)}
      </td>
      <td class="pr-3 text-gray-300 dark:text-neutral-600">
        <button
          class="grid size-7 place-items-center rounded-md transition-colors group-hover:text-gray-500 hover:bg-gray-100 dark:group-hover:text-neutral-400 dark:hover:bg-neutral-800"
          aria-label={`Details for ${label(d)}`}
          onClick={() => onOpen(d.mac)}
        >
          <Icon name="chevron" class="size-4" />
        </button>
      </td>
    </tr>
  );
}
