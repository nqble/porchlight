// Developer tools (Settings, after five clicks on the version). Run any check now, simulate alerts, reset a
// check's memory, read the log, see what's stored. The same actions work from the command line:
//   porchlight.exe --run speed-test,online-check
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'preact/hooks';
import { commands } from '../data/bindings';
import { Icon } from '../components/icons';

const inTauri = '__TAURI_INTERNALS__' in window;
const btn =
  'rounded-md border border-gray-200 bg-white px-2 py-1 text-left text-xs hover:bg-gray-50 disabled:opacity-50 dark:border-neutral-700 dark:bg-neutral-900 dark:hover:bg-neutral-800';

type Info = Awaited<ReturnType<typeof commands.debugInfo>>;

export function Developer({ onHide }: { onHide: () => void }) {
  const qc = useQueryClient();
  const q = useQuery({
    queryKey: ['debug'],
    queryFn: () => (inTauri ? commands.debugInfo() : Promise.resolve(null as Info | null)),
    refetchInterval: 5000,
  });
  const [busy, setBusy] = useState<string | null>(null);
  const [result, setResult] = useState<{ ok: boolean; text: string } | null>(null);
  const [showKv, setShowKv] = useState(false);
  const run = async (a: string) => {
    setBusy(a);
    setResult(null);
    try {
      setResult({ ok: true, text: await commands.debugAction(a) });
    } catch (e) {
      setResult({ ok: false, text: String(e) });
    }
    setBusy(null);
    qc.invalidateQueries();
  };
  const info = q.data;
  const groups: [string, (a: string) => boolean][] = [
    [
      'Run now',
      (a) => !a.startsWith('simulate-') && !a.startsWith('reset-') && a !== 'clear-test-alerts' && a !== 'dump',
    ],
    ['Simulate an alert', (a) => a.startsWith('simulate-') || a === 'clear-test-alerts'],
    ['Reset a check', (a) => a.startsWith('reset-')],
  ];
  const report = info
    ? [
        `Porchlight debug report ${new Date().toLocaleString()}`,
        `data ${info.dataDir}, database ${info.dbMb} MB, memory ${info.memoryMb} MB, running ${info.runningMinutes} min`,
        '',
        '--- log (last 200 lines) ---',
        info.log,
      ].join('\n')
    : '';

  return (
    <section>
      <div class="mb-2 flex items-baseline justify-between gap-3">
        <h3 class="text-xs font-semibold tracking-wider text-violet-600 uppercase dark:text-violet-400">Developer</h3>
        <button
          class="text-[11px] text-gray-500 hover:text-gray-700 dark:text-neutral-400 dark:hover:text-neutral-200"
          onClick={onHide}
        >
          Hide
        </button>
      </div>
      <div class="flex flex-col gap-4 rounded-xl border border-violet-200 bg-white p-4 dark:border-violet-900/60 dark:bg-neutral-900">
        {!inTauri && <p class="text-xs text-gray-500">Only works in the app.</p>}
        {info && (
          <dl class="num selectable grid grid-cols-2 gap-x-4 gap-y-1 text-xs">
            <dt class="text-gray-500 dark:text-neutral-400">Memory (app)</dt>
            <dd>{info.memoryMb} MB</dd>
            <dt class="text-gray-500 dark:text-neutral-400">Database</dt>
            <dd>{info.dbMb} MB</dd>
            <dt class="text-gray-500 dark:text-neutral-400">Running for</dt>
            <dd>
              {(info.runningMinutes ?? 0) < 120
                ? `${info.runningMinutes ?? 0} min`
                : `${Math.round((info.runningMinutes ?? 0) / 60)} h`}
            </dd>
            <dt class="text-gray-500 dark:text-neutral-400">Scanning now</dt>
            <dd>{info.scanning ? 'yes' : 'no'}</dd>
            <dt class="text-gray-500 dark:text-neutral-400">Data folder</dt>
            <dd class="truncate" title={info.dataDir}>
              {info.dataDir.replace(/^.*\\AppData\\/, '…\\AppData\\')}
            </dd>
          </dl>
        )}

        {info &&
          groups.map(([title, f]) => (
            <div>
              <div class="mb-1.5 text-xs font-semibold">{title}</div>
              <div class="grid grid-cols-2 gap-1.5">
                {info.actions
                  .filter(([a]) => f(a))
                  .map(([a, name]) => (
                    <button class={btn} disabled={!!busy} title={`--run ${a}`} onClick={() => run(a)}>
                      {busy === a ? <span class="text-violet-600 dark:text-violet-400">Running…</span> : name}
                    </button>
                  ))}
              </div>
            </div>
          ))}

        {result && (
          <p
            class={`selectable rounded-md px-3 py-2 text-xs ${result.ok ? 'bg-emerald-50 text-emerald-800 dark:bg-emerald-950/40 dark:text-emerald-300' : 'bg-rose-50 text-rose-800 dark:bg-rose-950/40 dark:text-rose-300'}`}
          >
            {result.text}
          </p>
        )}

        {info && (
          <div>
            <div class="mb-1.5 flex items-center justify-between">
              <span class="text-xs font-semibold">Log</span>
              <span class="flex gap-1.5">
                <button class={btn} onClick={() => navigator.clipboard.writeText(report)}>
                  Copy report
                </button>
                <button class={btn} onClick={() => commands.openDataFolder('debug.log')}>
                  Show file
                </button>
              </span>
            </div>
            <pre class="selectable max-h-56 overflow-auto rounded-md bg-gray-950 p-3 font-mono text-[10.5px] leading-relaxed whitespace-pre-wrap text-gray-200">
              {info.log.split('\n').reverse().join('\n') || 'Empty.'}
            </pre>
            <p class="mt-1 text-[11px] text-gray-500 dark:text-neutral-400">Newest first. Refreshes every 5 seconds.</p>
          </div>
        )}

        {info && (
          <div>
            <button class="flex items-center gap-1 text-xs font-semibold" onClick={() => setShowKv(!showKv)}>
              <Icon name="chevron" class={`size-3.5 transition-transform ${showKv ? 'rotate-90' : ''}`} />
              Stored state ({info.kv.length})
            </button>
            {showKv && (
              <table class="num selectable mt-1.5 w-full text-[11px]">
                <tbody>
                  {info.kv.map(([k, v]) => (
                    <tr class="border-t border-gray-100 align-top dark:border-neutral-800">
                      <td class="py-1 pr-3 font-medium whitespace-nowrap">{k}</td>
                      <td class="py-1 break-all text-gray-500 dark:text-neutral-400">{v}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
            <div class="mt-2 flex gap-1.5">
              <button class={btn} disabled={!!busy} onClick={() => run('dump')}>
                Save dump.json
              </button>
              <button class={btn} onClick={() => commands.openDataFolder(null)}>
                Open data folder
              </button>
            </div>
          </div>
        )}
        <p class="text-[11px] text-gray-500 dark:text-neutral-400">
          From a terminal: <span class="selectable font-mono">porchlight.exe --run speed-test</span> (several:
          comma-separated). Results go to the log.
        </p>
      </div>
    </section>
  );
}
