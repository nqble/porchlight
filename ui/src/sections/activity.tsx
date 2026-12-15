// Comings and goings: the feed of devices joining and leaving (Overview and Activity pages) and the legend of the
// 24-hour timeline. The charts themselves live in components/charts.tsx.
import { card } from '../components/ui';
import { dur, fmtDay, fmtTime, isNight, label, type Dashboard, type Presence } from '../data/lib';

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

export function Feed({ data, p, onOpen }: { data: Dashboard; p: Presence; onOpen: (mac: string) => void }) {
  const devs = new Map(data.devices.map((d) => [d.mac, d]));
  const items = p.events.slice(0, 120);
  let day = '';
  return (
    <>
      <div class={`${card} ${items.length ? 'pb-8' : 'mb-10'} max-h-[420px] overflow-auto`}>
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
                    <li class="sticky top-0 z-10 bg-white px-5 pt-4 pb-1 text-xs font-semibold text-gray-500 dark:bg-neutral-900 dark:text-neutral-400 after:pointer-events-none after:absolute after:inset-x-0 after:top-full after:h-2 after:bg-gradient-to-b after:from-white after:to-transparent dark:after:from-neutral-900">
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
          Times are within {data.settings.scanMinutes} minutes, the time between scans.
        </p>
      )}
    </>
  );
}
