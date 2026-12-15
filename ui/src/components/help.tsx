// The "?" next to an alert or warning: opens the page that explains it (docs/alerts/<topic>.md) in the web browser.
// The list of pages and their address are in src-tauri/src/network/links.rs.
import { commands } from '../data/bindings';
import { inTauri, onPress } from './ui';

/** The circle is small; the area that reacts reaches 8 px past it on every side. */
export function Help({ topic, about }: { topic: string; about: string }) {
  return (
    <button
      class="relative inline-grid size-[18px] shrink-0 place-items-center rounded-full border border-gray-300 bg-white text-[11px] leading-none font-semibold text-gray-500 after:absolute after:-inset-2 hover:border-brand-500 hover:text-brand-700 dark:border-neutral-600 dark:bg-neutral-900 dark:text-neutral-400 dark:hover:border-brand-400 dark:hover:text-brand-300"
      aria-label={`What "${about}" means (opens in your browser)`}
      title="What this means"
      {...onPress(() => {
        if (inTauri) void commands.openHelp(topic);
      })}
    >
      ?
    </button>
  );
}
