// "What's new": a version's release notes over the dimmed window. Opens by itself once after an update (App.tsx), and
// from Settings → Updates. The notes are read and checked in src-tauri/src/release_notes.rs; their format is in
// docs/RELEASING.md.
import { useEffect, useRef } from 'preact/hooks';
import { useReleaseNotes } from '../data/api';
import { commands, type NoteSection, type ReleaseNotes } from '../data/bindings';
import { inTauri, onPress } from '../components/ui';

/** Each kind of section: its icon, name and color. The kinds are listed in release_notes.rs. */
const LOOK: Record<string, [string, string, string]> = {
  new: ['✨', 'New', 'text-brand-700 dark:text-brand-300'],
  improved: ['🛠️', 'Improved', 'text-emerald-700 dark:text-emerald-400'],
  fixed: ['🐛', 'Fixed', 'text-rose-700 dark:text-rose-400'],
  performance: ['⚡', 'Performance', 'text-amber-700 dark:text-amber-400'],
  hood: ['🧰', 'Under the hood', 'text-gray-600 dark:text-neutral-400'],
};

export function ReleaseNotesDialog({ version, onClose }: { version: string; onClose: () => void }) {
  const notes = useReleaseNotes();
  const text = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const before = document.activeElement as HTMLElement | null;
    // the text has the focus, so the arrow and page keys scroll it
    text.current?.focus();
    // caught before Settings, which may be open behind and closes on Escape too
    const key = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.stopImmediatePropagation();
      onClose();
    };
    addEventListener('keydown', key, true);
    return () => {
      removeEventListener('keydown', key, true);
      before?.focus();
    };
  }, []);

  return (
    <div class="fixed inset-x-0 top-10 bottom-0 z-45 flex items-center justify-center p-6">
      <div class="drawer-fade absolute inset-0 bg-gray-950/30 dark:bg-black/60" onClick={onClose} />
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="notes-title"
        class="appear relative flex max-h-full w-full max-w-[560px] flex-col overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-2xl dark:border-neutral-800 dark:bg-neutral-900"
      >
        <h2 id="notes-title" class="px-6 pt-5 pb-3 text-xl font-semibold tracking-tight">
          What's new in Porchlight {version}
        </h2>
        <div ref={text} tabIndex={0} class="min-h-0 overflow-y-auto px-6 pb-6 text-sm outline-none">
          {notes.data ? (
            <NotesText notes={notes.data} />
          ) : (
            notes.isSuccess && <p class="text-gray-500 dark:text-neutral-400">This version has no release notes.</p>
          )}
        </div>
        <footer class="flex justify-end gap-2 border-t border-gray-100 px-6 py-3.5 dark:border-neutral-800">
          <button
            class="h-8 rounded-md px-3 text-sm text-brand-700 hover:underline dark:text-brand-300"
            {...onPress(() => {
              if (inTauri) void commands.openReleaseNotes();
            })}
          >
            View on GitHub
          </button>
          <button
            class="h-8 min-w-28 rounded-md bg-brand-600 px-4 text-sm font-medium text-white hover:bg-brand-700 dark:bg-brand-500 dark:hover:bg-brand-600"
            onClick={onClose}
          >
            Close
          </button>
        </footer>
      </div>
    </div>
  );
}

/** The notes themselves; Settings shows them for a waiting update too. */
export function NotesText({ notes }: { notes: ReleaseNotes }) {
  return (
    <div class="selectable space-y-5">
      {notes.intro.map((line) => (
        <p>
          <Line text={line} />
        </p>
      ))}
      {notes.sections.map((section) => (
        <Section section={section} />
      ))}
    </div>
  );
}

function Section({ section }: { section: NoteSection }) {
  const [icon, name, color] = LOOK[section.kind] ?? ['', section.kind, ''];
  return (
    <section>
      <h3 class={`mb-2 font-semibold ${color}`}>
        <span aria-hidden="true">{icon}</span> {name}
        {section.note && <span class="font-normal text-gray-500 dark:text-neutral-400"> · {section.note}</span>}
      </h3>
      <ul class="list-disc space-y-1.5 pl-5 marker:text-gray-300 dark:marker:text-neutral-600">
        {section.items.map((item) => (
          <li>
            <Line text={item} />
          </li>
        ))}
      </ul>
    </section>
  );
}

/** One line with its **bold** and `code`. Built from elements, never as HTML, so a release can't put anything else in
 *  the window. */
function Line({ text }: { text: string }) {
  return (
    <>
      {text.split(/(\*\*[^*]+\*\*|`[^`]+`)/).map((part) => {
        if (part.startsWith('**')) return <strong class="font-semibold">{part.slice(2, -2)}</strong>;
        if (part.startsWith('`')) return <code class="font-mono text-xs">{part.slice(1, -1)}</code>;
        return part;
      })}
    </>
  );
}
