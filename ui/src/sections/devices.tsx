// The Devices tab: who is on the Wi-Fi now, grouped by kind, each row with its week of presence; the
// "devices not seen for 30 days" list; and the recent activity feed on the Overview tab.
import { useEffect, useRef, useState } from 'preact/hooks';
import { useForget, useMarkKnown, useRename } from '../data/api';
import { Icon } from '../components/icons';
import {
  DAY,
  ago,
  dur,
  fmtDate,
  fmtDay,
  fmtTime,
  isNight,
  kind,
  label,
  shortVendor,
  type Dashboard,
  type Device,
  type Presence,
} from '../data/lib';
import { card, SectionHead } from '../components/ui';

type Filter = 'online' | 'new' | 'all';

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
          <li class="flex items-center gap-3 px-5 py-2.5 text-sm">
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

export function Legend() {
  return (
    <span class="flex items-center gap-4">
      <span class="flex items-center gap-1.5">
        <i class="inline-block h-2 w-3 rounded-sm bg-brand-500 dark:bg-brand-400" />
        On the Wi-Fi
      </span>
      <span class="flex items-center gap-1.5">
        <i class="inline-block h-2 w-3 rounded-sm bg-gray-100 ring-1 ring-gray-200 dark:bg-neutral-800 dark:ring-neutral-700" />
        Night, 12–6 AM
      </span>
      <span class="flex items-center gap-1.5">
        <i class="hatch inline-block h-2 w-3 rounded-sm ring-1 ring-gray-200 dark:ring-neutral-700" />
        PC off, no scans
      </span>
    </span>
  );
}

export const GROUPS: [string, string[]][] = [
  ['Phones, tablets and computers', ['phone', 'tablet', 'computer']],
  ['TV and speakers', ['tv', 'speaker']],
  ['Smart home', ['thermo', 'fan', 'plug']],
  ['Network', ['router']],
  ['Not sure what it is', ['unknown']],
];

export function Devices({
  devices,
  online,
  fresh,
  p,
  now,
  onOpen,
}: {
  devices: Device[];
  online: Device[];
  fresh: Device[];
  p: Presence;
  now: number;
  onOpen: (mac: string) => void;
}) {
  const [filter, setFilter] = useState<Filter>((localStorage.getItem('filter') as Filter) ?? 'online');
  const pick = (f: Filter) => {
    setFilter(f);
    localStorage.setItem('filter', f);
  };
  const list = (filter === 'online' ? online : filter === 'new' ? fresh : devices)
    .slice()
    .sort(
      (a, b) =>
        Number(p.onlineNow(b.mac)) - Number(p.onlineNow(a.mac)) ||
        Number(b.isNew) - Number(a.isNew) ||
        (filter === 'all' ? (b.lastSeen ?? 0) - (a.lastSeen ?? 0) : label(a).localeCompare(label(b))),
    );
  const counts = new Map<string, number>();
  devices.forEach((d) => counts.set(label(d), (counts.get(label(d)) ?? 0) + 1));
  const dups = new Set([...counts].filter(([, n]) => n > 1).map(([l]) => l));
  const tabs: [Filter, string, number][] = [
    ['online', 'Online now', online.length],
    ['new', 'New', fresh.length],
    ['all', 'All', devices.length],
  ];
  return (
    <>
      <SectionHead title="Devices">
        <div
          class="inline-flex gap-0.5 rounded-lg bg-gray-100 p-0.5 dark:bg-neutral-800"
          role="group"
          aria-label="Show devices"
        >
          {tabs.map(([f, name, n]) => (
            <button
              aria-pressed={filter === f}
              onClick={() => pick(f)}
              class={`rounded-md px-3 py-1 text-[13px] transition-colors ${filter === f ? 'bg-white font-semibold text-gray-900 shadow-sm dark:bg-neutral-950 dark:text-neutral-100' : 'text-gray-500 hover:text-gray-800 dark:text-neutral-400 dark:hover:text-neutral-200'}`}
            >
              {name} <span class="num text-gray-500 dark:text-neutral-400">{n}</span>
            </button>
          ))}
        </div>
      </SectionHead>
      <div class={`${card} overflow-hidden`}>
        <table class="w-full border-collapse text-sm">
          <thead>
            <tr class="border-b border-gray-100 text-left text-[11px] font-semibold tracking-wider text-gray-500 uppercase dark:border-neutral-800 dark:text-neutral-400">
              <th class="px-4 py-3 font-semibold">Device</th>
              <th class="px-4 py-3 font-semibold">Status</th>
              <th class="px-4 py-3 font-semibold max-[900px]:hidden">First seen</th>
              <th class="px-4 py-3 font-semibold max-[900px]:hidden">Address</th>
              <th class="w-8">
                <span class="sr-only">Details</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {list.length ? (
              GROUPS.map(([gname, kinds]) => {
                const rows = list.filter((d) => kinds.includes(kind(d)[0]));
                if (!rows.length) return null;
                return (
                  <>
                    <tr class="bg-gray-50/70 dark:bg-neutral-800/30">
                      <td
                        colSpan={5}
                        class="px-4 pt-3 pb-1.5 text-xs font-semibold text-gray-500 dark:text-neutral-400"
                      >
                        {gname} <span class="num font-normal text-gray-500 dark:text-neutral-400">{rows.length}</span>
                      </td>
                    </tr>
                    {rows.map((d) => (
                      <Row key={d.mac} d={d} p={p} now={now} dup={dups.has(label(d))} onOpen={onOpen} />
                    ))}
                  </>
                );
              })
            ) : (
              <tr>
                <td colSpan={5} class="px-4 py-12 text-center text-gray-500 dark:text-neutral-400">
                  {filter === 'new' ? 'No new devices this week.' : 'No devices to show.'}
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </>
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
  const firstScan = p.scans[0]?.t ?? 0;
  const [editing, setEditing] = useState(false);
  const rename = useRename();
  const known = useMarkKnown();
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (editing) input.current?.select();
  }, [editing]);
  const save = () => {
    const v = input.current?.value.trim() ?? '';
    rename.mutate({ mac: d.mac, name: v && v !== label(d) ? v : v ? (d.nickname ?? null) : null });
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
                  if (e.key === 'Enter') save();
                  if (e.key === 'Escape') setEditing(false);
                }}
                onBlur={save}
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
                  <span class="rounded bg-brand-50 px-1.5 py-px text-[10px] font-bold tracking-wide text-brand-700 dark:bg-brand-950 dark:text-brand-300">
                    NEW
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
            {since && since > firstScan && (
              <span class="text-gray-500 dark:text-neutral-400">
                · {now - since < p.every ? 'just joined' : dur(now - since)}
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
      <td class="num px-4 py-2.5 text-[13px] text-gray-500 max-[900px]:hidden dark:text-neutral-400">
        {fmtDate(d.firstSeen ?? 0)}
      </td>
      <td class="num selectable px-4 py-2.5 text-xs leading-snug text-gray-500 max-[900px]:hidden dark:text-neutral-400">
        <span class="block">{d.ip}</span>
        {d.mac !== 'THIS-PC' && <span class="block">{d.mac}</span>}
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

// ---------- feed ----------
export function Feed({ data, p, onOpen }: { data: Dashboard; p: Presence; onOpen: (mac: string) => void }) {
  const devs = new Map(data.devices.map((d) => [d.mac, d]));
  const items = p.events.slice(0, 120);
  let day = '';
  return (
    <>
      <div class={`${card} ${items.length ? 'pb-8' : 'mb-10'} max-h-[420px] overflow-auto pt-1`}>
        {items.length ? (
          <ul>
            {items.map((e) => {
              const d = devs.get(e.mac);
              if (!d) return null;
              const dd = fmtDay(e.t),
                sep = dd !== day;
              day = dd;
              return (
                <>
                  {sep && (
                    <li class="sticky top-0 bg-white/95 px-5 pt-3 pb-1 text-xs font-semibold text-gray-500 backdrop-blur dark:bg-neutral-900/95 dark:text-neutral-400">
                      {dd}
                    </li>
                  )}
                  <li class="flex items-start gap-3 px-5 py-2 text-sm">
                    <span class="num w-16 shrink-0 pt-px text-xs text-gray-500 dark:text-neutral-400">
                      {fmtTime(e.t)}
                    </span>
                    <i
                      class={`mt-1.5 size-2 shrink-0 rounded-full ${e.type === 'leave' ? 'bg-gray-300 dark:bg-neutral-700' : e.type === 'new' ? 'bg-brand-500' : 'bg-good'}`}
                    />
                    <span class="min-w-0">
                      <button class="text-left font-medium hover:underline" onClick={() => onOpen(d.mac)}>
                        {label(d)}
                        {data.devices.filter((x) => label(x) === label(d)).length > 1 && (
                          <span class="num font-normal text-gray-500 dark:text-neutral-400">
                            {' '}
                            .{d.ip.split('.').pop()}
                          </span>
                        )}
                      </button>{' '}
                      <span class="text-gray-500 dark:text-neutral-400">
                        {e.type === 'new'
                          ? 'connected for the first time'
                          : e.type === 'join'
                            ? 'connected'
                            : 'disconnected'}
                      </span>
                      {e.was != null && e.type !== 'new' && (
                        <span class="text-gray-500 dark:text-neutral-400">
                          {' '}
                          · {e.type === 'join' ? `after ${dur(e.was)} away` : `was on for ${dur(e.was)}`}
                        </span>
                      )}
                      {isNight(e.t) && e.type === 'new' && (
                        <span class="ml-1.5 rounded bg-amber-50 px-1.5 py-px text-[10px] font-semibold text-amber-700 dark:bg-amber-950 dark:text-amber-300">
                          Late night
                        </span>
                      )}
                    </span>
                  </li>
                </>
              );
            })}
          </ul>
        ) : (
          <div class="px-6 py-12 text-center text-sm text-gray-500 dark:text-neutral-400">
            Nothing yet. Devices connecting and disconnecting show up here after a few scans.
          </div>
        )}
        {items.length > 0 && (
          <div
            aria-hidden="true"
            class="pointer-events-none sticky -bottom-8 -mb-8 h-8 bg-gradient-to-t from-white to-transparent dark:from-neutral-900"
          />
        )}
      </div>
      {items.length > 0 && (
        <p class="mt-2 mb-10 text-xs text-gray-500 dark:text-neutral-400">
          "Disconnected" means it stopped answering scans: turned off, asleep (phones often drop Wi-Fi to save battery)
          or away from home. Scans run every {data.settings.scanMinutes} minutes, so times are within that.
        </p>
      )}
    </>
  );
}
