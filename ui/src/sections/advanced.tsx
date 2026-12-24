// The Advanced view: a sidebar of pages (Overview, Devices, Internet, Router, Wi-Fi, Activity, Alerts) and the page
// picked. The pieces each page shows live in the other files of sections/; this file only lays them out.
import { Heatmap, Timeline } from '../components/charts';
import { Help } from '../components/help';
import { Icon } from '../components/icons';
import { GitHubMark } from '../components/logo';
import { card, inTauri, Kpi, onPress, PageHead, SectionHead } from '../components/ui';
import { commands } from '../data/bindings';
import { fmtDate, fmtTime, label, type Dashboard, type Presence } from '../data/lib';
import { dnsAnswer, needsLook, netName, newDevices, openAlerts } from '../data/status';
import { AlertsPage } from './alerts';
import { Feed, Legend } from './activity';
import { Devices } from './devices';
import { History, OutageList, ResponseChart } from './health';
import { PrivacyCard, RouterCard, SpeedCard } from './internet';
import { NearbyList, SafetyChecks, WifiSignal } from './wifi';

export type Page = 'overview' | 'devices' | 'internet' | 'router' | 'wifi' | 'activity' | 'alerts';
export const PAGES: Page[] = ['overview', 'devices', 'internet', 'router', 'wifi', 'activity', 'alerts'];

const NAV: [Page, string, string][] = [
  ['overview', 'Overview', 'home'],
  ['devices', 'Devices', 'computer'],
  ['internet', 'Internet', 'globe'],
  ['router', 'Router', 'router'],
  ['wifi', 'Wi-Fi', 'wifi'],
  ['activity', 'Activity', 'activity'],
  ['alerts', 'Alerts', 'bell'],
];

export function AdvancedView({
  data,
  p,
  page,
  onPage,
  onOpen,
}: {
  data: Dashboard;
  p: Presence;
  page: Page;
  onPage: (page: Page) => void;
  onOpen: (mac: string) => void;
}) {
  return (
    <div class="flex h-full">
      <Sidebar data={data} page={page} onPage={onPage} />
      <main id="page" class="min-w-0 flex-1 overflow-y-auto px-[26px] pt-[22px] pb-8">
        <div key={page} class="appear mx-auto max-w-6xl">
          <Content data={data} p={p} page={page} onPage={onPage} onOpen={onOpen} />
        </div>
      </main>
    </div>
  );
}

/** The GitHub logo: a square icon button like the gear in the title bar, lined up with the icons above it. */
function RepositoryLink() {
  return (
    <button
      class="ml-0.5 grid size-8 place-items-center rounded-md text-gray-400 hover:bg-gray-100 hover:text-gray-900 dark:text-neutral-500 dark:hover:bg-neutral-800 dark:hover:text-neutral-100"
      aria-label="Porchlight on GitHub (opens in your browser)"
      title="Porchlight on GitHub"
      {...onPress(() => {
        if (inTauri) void commands.openRepository();
      })}
    >
      <GitHubMark class="size-[18px]" />
    </button>
  );
}

function Sidebar({ data, page, onPage }: { data: Dashboard; page: Page; onPage: (page: Page) => void }) {
  const n = needsLook(data);
  const h = data.health;
  const internetBad = h.outages.some((o) => o.ongoing) || dnsAnswer(data).state === 'skipped';
  return (
    <nav
      class="flex w-52 shrink-0 flex-col gap-0.5 border-r border-gray-200 bg-white px-2.5 py-3.5 dark:border-neutral-800 dark:bg-neutral-900"
      aria-label="Pages"
    >
      {NAV.map(([k, name, icon]) => (
        <button
          aria-current={page === k ? 'page' : undefined}
          onClick={() => onPage(k)}
          class={`flex items-center gap-2.5 rounded-md px-2.5 py-[7px] text-left text-[13.5px] transition-colors ${page === k ? 'bg-brand-50 font-semibold text-brand-700 dark:bg-brand-500/15 dark:text-brand-300' : 'text-gray-500 hover:bg-gray-100 hover:text-gray-800 dark:text-neutral-400 dark:hover:bg-neutral-800 dark:hover:text-neutral-100'}`}
        >
          <Icon name={icon} class="size-[15px]" />
          {name}
          {k === 'devices' && <span class="num ml-auto text-[11.5px] text-gray-400">{data.devices.length}</span>}
          {k === 'internet' && internetBad && (
            <span class="ml-auto size-2 rounded-full bg-rose-600 dark:bg-rose-400" aria-label="needs a look" />
          )}
          {k === 'alerts' && n > 0 && (
            <span class="num ml-auto rounded-full bg-rose-600 px-[7px] text-[11px] font-bold text-white dark:bg-rose-500">
              {n}
            </span>
          )}
        </button>
      ))}
      <div class="flex-1" />
      <RepositoryLink />
    </nav>
  );
}

function Content({
  data,
  p,
  page,
  onPage,
  onOpen,
}: {
  data: Dashboard;
  p: Presence;
  page: Page;
  onPage: (page: Page) => void;
  onOpen: (mac: string) => void;
}) {
  const now = data.status.generated || Date.now(); // 0 before the first scan
  const devices = data.devices;
  const online = devices.filter((d) => p.onlineNow(d.mac));
  const h = data.health;
  const router = data.status.router || '—';

  if (page === 'devices') return <Devices data={data} online={online} p={p} now={now} onOpen={onOpen} />;

  if (page === 'internet')
    return (
      <>
        <PageHead title="Internet" sub={h.lastCheck ? `Checked ${fmtTime(h.lastCheck)}` : undefined} />
        <section class="mb-8 grid grid-cols-[minmax(0,1fr)_340px] gap-6 max-[1100px]:grid-cols-1">
          <div class={`${card} p-5`}>
            <ResponseChart h={h} now={Date.now()} />
          </div>
          <div class={`${card} self-start overflow-hidden`}>
            <div class="flex items-center gap-2 border-b border-gray-100 px-5 py-3 text-sm font-semibold dark:border-neutral-800">
              Outages this week
              {h.outages.length > 0 && <Help topic="outage" about="Outages" />}
            </div>
            <OutageList h={h} />
          </div>
        </section>
        <section class="mb-8 grid grid-cols-2 items-start gap-6 max-[1000px]:grid-cols-1">
          <PrivacyCard data={data} />
          <SpeedCard data={data} />
        </section>
        <SectionHead
          title="History"
          note={
            devices.length
              ? `${devices.length} devices since ${fmtDate(Math.min(...devices.map((d) => d.firstSeen ?? now)))}`
              : undefined
          }
        />
        <div class={`${card} mb-4 p-5`}>
          <History daily={data.daily} />
        </div>
      </>
    );

  if (page === 'router')
    return (
      <>
        <PageHead title="Router" sub={router} />
        <div class="max-w-3xl">
          <RouterCard data={data} />
        </div>
      </>
    );

  if (page === 'wifi')
    return (
      <>
        <PageHead
          title="Wi-Fi"
          sub={data.wifi.checked ? `Listened ${fmtTime(data.wifi.checked)}` : 'Listens with each scan'}
        />
        <div class="grid grid-cols-[minmax(0,1fr)_340px] gap-6 max-[1100px]:grid-cols-1">
          <div class={`${card} p-5`}>
            <WifiSignal w={data.wifi} scanMinutes={data.settings.scanMinutes || 15} gap={p.gap} />
          </div>
          <div class={`${card} self-start overflow-hidden`}>
            <div class="border-b border-gray-100 px-5 py-3 text-sm font-semibold dark:border-neutral-800">
              Networks nearby{' '}
              {data.wifi.nearby.length ? (
                <span class="num font-normal text-gray-500 dark:text-neutral-400">
                  {new Set(data.wifi.nearby.map((n) => n.ssid)).size}
                </span>
              ) : null}
            </div>
            <NearbyList w={data.wifi} />
          </div>
        </div>
      </>
    );

  if (page === 'activity')
    return (
      <>
        <PageHead title="Activity" sub={`${p.scans.length} scans this week`} />
        <SectionHead title="Last 24 hours" note={<Legend />} />
        <div class={`${card} mb-8 p-5`}>
          <Timeline devices={devices} p={p} now={now} />
        </div>
        <SectionHead title="Busy times this week" note="Most devices online in each hour" />
        <div class={`${card} mb-8 p-5`}>
          <Heatmap p={p} now={now} />
        </div>
        <SectionHead title="Comings and goings" />
        <Feed data={data} p={p} onOpen={onOpen} />
      </>
    );

  if (page === 'alerts')
    return (
      <>
        <PageHead title="Alerts" />
        <AlertsPage data={data} onOpen={onOpen} />
      </>
    );

  const fresh = newDevices(data);
  const alerts = openAlerts(data);
  const outages = h.outages.length;
  return (
    <>
      <PageHead
        title="Overview"
        sub={`${netName(data)} · Router ${router}${data.online.provider ? ` · ${data.online.provider}` : ''}`}
      />
      <div class="mb-3 grid grid-cols-4 gap-2.5 max-[1000px]:grid-cols-2">
        <Kpi
          label="On the Wi-Fi now"
          value={online.length}
          hint={`of ${devices.length} seen`}
          onClick={() => onPage('devices')}
        />
        <Kpi
          label="New this week"
          value={fresh.length}
          hint={fresh.length ? fresh.map((d) => label(d)).join(', ') : 'Nothing new joined'}
          tone={fresh.length ? 'warn' : undefined}
          onClick={() => onPage('devices')}
        />
        <Kpi
          label="Internet this week"
          value={h.internetUptime != null ? `${h.internetUptime}%` : '—'}
          hint={
            h.internetUptime == null
              ? 'Checking every minute'
              : `${outages ? `${outages} outage${outages > 1 ? 's' : ''}` : 'No outages'}${h.internetTypicalMs != null ? ` · ${Math.round(h.internetTypicalMs)} ms typical` : ''}`
          }
          tone={h.outages.some((o) => o.ongoing) ? 'bad' : undefined}
          onClick={() => onPage('internet')}
        />
        <Kpi
          label="Open alerts"
          value={alerts.length}
          hint={alerts.length ? alerts.map((a) => a.title).join(', ') : 'None'}
          tone={alerts.length ? 'bad' : undefined}
          onClick={() => onPage('alerts')}
        />
      </div>
      <div class="mb-8 grid grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)] gap-3 max-[1150px]:grid-cols-1">
        <div class={`${card} p-5`}>
          <ResponseChart h={h} now={Date.now()} />
        </div>
        <SafetyChecks data={data} onGo={onPage} narrow />
      </div>
      <SectionHead title="Recent activity">
        <button
          class="text-[12.5px] text-gray-500 hover:text-gray-800 dark:text-neutral-400 dark:hover:text-neutral-100"
          onClick={() => onPage('activity')}
        >
          All activity →
        </button>
      </SectionHead>
      <Feed data={data} p={p} onOpen={onOpen} />
    </>
  );
}
