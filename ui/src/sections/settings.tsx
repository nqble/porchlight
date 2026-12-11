// Settings: a floating panel from the gear button. Every change saves at once (no Save button).
import { useEffect, useRef, useState } from 'preact/hooks';
import { Developer } from './developer';
import type { ComponentChildren } from 'preact';
import {
  useAutostart,
  useCheckUpdate,
  useExport,
  useHomeWifi,
  useInstallUpdate,
  useSettings,
  useUpdateProgress,
} from '../data/api';
import { PANEL, Switch } from './details';
import { Icon } from '../components/icons';
import { applyTheme, savedTheme, type Dashboard, type Settings, type ThemeChoice } from '../data/lib';
import { commands } from '../data/bindings';

const inTauri = '__TAURI_INTERNALS__' in window;

export function SettingsPanel({ data, onClose }: { data: Dashboard; onClose: () => void }) {
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const prev = document.activeElement as HTMLElement | null;
    panel.current?.focus();
    const key = (e: KeyboardEvent) => e.key === 'Escape' && onClose();
    addEventListener('keydown', key);
    return () => {
      removeEventListener('keydown', key);
      prev?.focus();
    };
  }, []);
  const save = useSettings();
  const s: Settings = save.isPending && save.variables ? save.variables : data.settings;
  const set = (patch: Partial<Settings>) => save.mutate({ ...s, ...patch });
  const auto = useAutostart();
  const autostart = auto.isPending ? !!auto.variables : data.autostart;
  const exp = useExport();
  const home = useHomeWifi();
  const [theme, setTheme] = useState<ThemeChoice>(savedTheme());
  const pickTheme = (t: ThemeChoice) => {
    applyTheme(t);
    setTheme(t);
    if (inTauri) commands.setTheme(t);
  };
  const [dev, setDev] = useState(localStorage.getItem('dev') === '1');
  const [taps, setTaps] = useState(0);
  const ssids = [...new Set(data.wifi.nearby.map((n) => n.ssid).filter(Boolean))];

  return (
    <div class="fixed inset-0 z-40">
      <div class="drawer-fade absolute inset-0 bg-gray-950/20 dark:bg-black/50" onClick={onClose} />
      <div ref={panel} tabIndex={-1} role="dialog" aria-modal="true" aria-label="Settings" class={PANEL}>
        <div class="sticky top-0 z-10 flex items-center justify-between rounded-t-2xl border-b border-gray-200 bg-white/95 px-6 py-4 backdrop-blur dark:border-neutral-800 dark:bg-neutral-900/95">
          <h2 class="text-lg font-semibold tracking-tight">Settings</h2>
          <button
            class="rounded-md p-1.5 text-gray-500 dark:text-neutral-400 transition-colors hover:bg-gray-100 hover:text-gray-700 dark:hover:bg-neutral-800 dark:hover:text-neutral-200"
            aria-label="Close"
            onClick={onClose}
          >
            <Icon name="x" />
          </button>
        </div>

        <div class="flex flex-col gap-6 px-6 py-5">
          <Group title="Appearance">
            <Row stack title="Theme" sub="Match Windows follows your PC's light or dark mode">
              <Segmented
                value={theme}
                onChange={pickTheme}
                options={[
                  ['system', 'Match Windows'],
                  ['light', 'Light'],
                  ['dark', 'Dark'],
                ]}
              />
            </Row>
            <Row title="Start with Windows" sub="Runs quietly in the tray after you sign in">
              <Switch on={autostart} onChange={(v) => auto.mutate(v)} label="Start with Windows" />
            </Row>
          </Group>

          <Group title="Scanning">
            <Row stack title="Look for devices every" sub="More often finds short visits; less often uses less">
              <Segmented
                value={String(s.scanMinutes)}
                onChange={(v) => set({ scanMinutes: Number(v) })}
                options={[
                  ['5', '5 min'],
                  ['15', '15 min'],
                  ['30', '30 min'],
                  ['60', '1 hour'],
                ]}
              />
            </Row>
            <Row
              title="Listen for nearby Wi-Fi"
              sub="Checks for fake copies of your Wi-Fi. Needs Wi-Fi turned on; it only listens"
            >
              <Switch on={s.wifiListen} onChange={(v) => set({ wifiListen: v })} label="Listen for nearby Wi-Fi" />
            </Row>
            {s.wifiListen && ssids.length > 0 && (
              <Row title="Your Wi-Fi network" sub="The one to protect from copies">
                <select
                  class="h-8 max-w-44 rounded-md border border-gray-200 bg-white px-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                  value={data.wifi.homeSsid ?? ''}
                  onChange={(e) => home.mutate((e.target as HTMLSelectElement).value)}
                >
                  {!data.wifi.homeSsid && <option value="">Choose…</option>}
                  {ssids.map((n) => (
                    <option value={n}>{n}</option>
                  ))}
                </select>
              </Row>
            )}
          </Group>

          <Group title="Notifications">
            <Row title="A new device joins" sub="The first time a device is ever seen">
              <Switch on={s.notifyNew} onChange={(v) => set({ notifyNew: v })} label="New device notifications" />
            </Row>
            <Row title="Security warnings" sub="Fake Wi-Fi, router impersonation, risky services, DNS changes">
              <Switch
                on={s.notifySecurity}
                onChange={(v) => set({ notifySecurity: v })}
                label="Security warning notifications"
              />
            </Row>
            <Row title="Devices you follow arrive" sub="Set per device with the bell in its details">
              <Switch
                on={s.notifyWatched}
                onChange={(v) => set({ notifyWatched: v })}
                label="Followed device notifications"
              />
            </Row>
            {!s.notifySecurity && (
              <p class="rounded-md bg-amber-50 px-3 py-2 text-xs text-amber-900 dark:bg-amber-950/30 dark:text-amber-200">
                Security warnings still show in the app, but you won't get a pop-up when they happen.
              </p>
            )}
          </Group>

          <Group title="Online checks" note="The only checks that leave your home network">
            <Row
              title="Privacy check every 6 hours"
              sub="Uses Mullvad's free public check (am.i.mullvad.net) to see which DNS servers answer you and which address the internet sees"
            >
              <Switch
                on={s.onlineChecks}
                onChange={(v) => set({ onlineChecks: v })}
                label="Privacy check every 6 hours"
              />
            </Row>
            <Row
              title="Nightly speed test"
              sub="Needs Ookla's free Speedtest CLI (see the README). About 25 seconds, between 2 and 5 AM. Results are shared with Ookla, as on speedtest.net"
            >
              <Switch on={s.speedTest} onChange={(v) => set({ speedTest: v })} label="Nightly speed test" />
            </Row>
          </Group>

          <Group title="Your data" note="Everything stays on this PC">
            <Row title="Export to a spreadsheet" sub="Device list and daily history as CSV files, saved in Downloads">
              <button
                class="inline-flex h-8 items-center gap-1.5 rounded-md border border-gray-200 bg-white px-3 text-sm font-medium hover:bg-gray-50 disabled:opacity-60 dark:border-neutral-700 dark:bg-neutral-900 dark:hover:bg-neutral-800"
                disabled={exp.isPending || !inTauri}
                onClick={() => exp.mutate()}
              >
                <Icon name="download" class="size-4" />
                {exp.isPending ? 'Saving…' : exp.isSuccess ? 'Saved' : 'Export'}
              </button>
            </Row>
            {exp.isError && <p class="text-xs text-rose-600">{String(exp.error)}</p>}
          </Group>

          <UpdatesGroup data={data} settings={s} set={set} />

          {dev && (
            <Developer
              onHide={() => {
                localStorage.removeItem('dev');
                setDev(false);
              }}
            />
          )}

          {/* Five clicks on the version show the Developer section (and it stays until hidden). */}
          <p
            class="text-center text-xs text-gray-500 dark:text-neutral-400"
            onClick={() => {
              const n = taps + 1;
              setTaps(n);
              if (n >= 5) {
                localStorage.setItem('dev', '1');
                setDev(true);
              }
            }}
          >
            Porchlight {data.version} · open source · runs only on this PC
          </p>
        </div>
      </div>
    </div>
  );
}

/** Updates: the daily check, "Check now", and "Update now" with its download progress (checks/updates.rs). */
function UpdatesGroup({
  data,
  settings,
  set,
}: {
  data: Dashboard;
  settings: Settings;
  set: (patch: Partial<Settings>) => void;
}) {
  const check = useCheckUpdate();
  const install = useInstallUpdate();
  const progress = useUpdateProgress();
  const update = data.update;
  const percent = progress && progress[1] ? Math.round((progress[0] / progress[1]) * 100) : null;
  const failed = install.isError ? install.error : check.isError ? check.error : null;
  return (
    <Group title="Updates" note={`You have version ${data.version}`}>
      <Row
        title="Check for updates once a day"
        sub="Asks GitHub whether a newer Porchlight is out. Nothing about your network is sent, and nothing installs until you click Update now"
      >
        <Switch
          on={settings.updateCheck}
          onChange={(v) => set({ updateCheck: v })}
          label="Check for updates once a day"
        />
      </Row>
      {update ? (
        <Row
          title={`Version ${update.version} is ready`}
          sub={
            install.isPending
              ? `Downloading${percent === null ? '' : ` ${percent}%`}… Porchlight restarts by itself when it's done`
              : 'Takes a few seconds; Porchlight restarts by itself. Your devices and history stay'
          }
        >
          <button class={BUTTON_PRIMARY} disabled={install.isPending || !inTauri} onClick={() => install.mutate()}>
            <Icon name="download" class="size-4" />
            {install.isPending ? 'Updating…' : 'Update now'}
          </button>
        </Row>
      ) : (
        <Row
          title={check.isSuccess ? 'Porchlight is up to date' : 'Check for a newer version'}
          sub={check.isSuccess ? `Version ${data.version} is the newest` : undefined}
        >
          <button class={BUTTON} disabled={check.isPending || !inTauri} onClick={() => check.mutate()}>
            <Icon name="refresh" class={`size-4 ${check.isPending ? 'spin' : ''}`} />
            {check.isPending ? 'Checking…' : 'Check now'}
          </button>
        </Row>
      )}
      {update?.notes && (
        <div class="px-4 py-3">
          <p class="text-xs font-medium">What's new</p>
          <p class="selectable mt-1 max-h-40 overflow-auto text-xs whitespace-pre-wrap text-gray-600 dark:text-neutral-300">
            {update.notes}
          </p>
        </div>
      )}
      {failed && <p class="px-4 py-3 text-xs text-rose-600 dark:text-rose-400">{String(failed)}</p>}
    </Group>
  );
}

const BUTTON =
  'inline-flex h-8 items-center gap-1.5 rounded-md border border-gray-200 bg-white px-3 text-sm font-medium hover:bg-gray-50 disabled:opacity-60 dark:border-neutral-700 dark:bg-neutral-900 dark:hover:bg-neutral-800';
const BUTTON_PRIMARY =
  'inline-flex h-8 items-center gap-1.5 rounded-md bg-brand-600 px-3 text-sm font-medium text-white hover:bg-brand-700 disabled:opacity-70 dark:bg-brand-500 dark:hover:bg-brand-600';

function Group({ title, note, children }: { title: string; note?: string; children: ComponentChildren }) {
  return (
    <section>
      <div class="mb-2 flex items-baseline justify-between gap-3">
        <h3 class="text-xs font-semibold tracking-wider text-gray-500 uppercase dark:text-neutral-400">{title}</h3>
        {note && <span class="text-[11px] text-gray-500 dark:text-neutral-400">{note}</span>}
      </div>
      <div class="divide-y divide-gray-100 rounded-xl border border-gray-200/70 bg-white dark:divide-neutral-800 dark:border-neutral-800 dark:bg-neutral-900">
        {children}
      </div>
    </section>
  );
}

function Row({
  title,
  sub,
  stack,
  children,
}: {
  title: string;
  sub?: string;
  stack?: boolean;
  children: ComponentChildren;
}) {
  return (
    <div class={`flex gap-4 px-4 py-3 ${stack ? 'flex-col items-start gap-2.5' : 'items-center justify-between'}`}>
      <span class="min-w-0">
        <span class="block text-sm font-medium">{title}</span>
        {sub && <span class="block text-xs text-gray-500 dark:text-neutral-400">{sub}</span>}
      </span>
      <span class="shrink-0">{children}</span>
    </div>
  );
}

function Segmented<T extends string>({
  value,
  onChange,
  options,
}: {
  value: T;
  onChange: (v: T) => void;
  options: [T, string][];
}) {
  return (
    <div class="inline-flex gap-0.5 rounded-lg bg-gray-100 p-0.5 dark:bg-neutral-800" role="radiogroup">
      {options.map(([v, name]) => (
        <button
          role="radio"
          aria-checked={value === v}
          onClick={() => onChange(v)}
          class={`rounded-md px-2 py-1 text-xs whitespace-nowrap transition-colors ${value === v ? 'bg-white font-semibold text-gray-900 shadow-sm dark:bg-neutral-950 dark:text-neutral-100' : 'text-gray-500 hover:text-gray-800 dark:text-neutral-400 dark:hover:text-neutral-200'}`}
        >
          {name}
        </button>
      ))}
    </div>
  );
}
