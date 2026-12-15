// Small building blocks shared by every section: cards, banners, number tiles, section headings and dots.
import type { ComponentChildren } from 'preact';
import { Icon } from './icons';
import { commands } from '../data/bindings';
import { Help } from './help';

export const card =
  'rounded-xl border border-gray-200/70 bg-white shadow-sm shadow-gray-900/[0.03] dark:border-neutral-800 dark:bg-neutral-900 dark:shadow-none';

export const inTauri = '__TAURI_INTERNALS__' in window;

/** For buttons that open the web browser: get ready when the pointer arrives, and act on press, not release, which saves
 *  the length of a click. The keyboard has no press; its click arrives with `detail` 0. */
export const onPress = (action: () => void) => ({
  onPointerEnter: () => {
    if (inTauri) void commands.prepareBrowser();
  },
  onPointerDown: (e: PointerEvent) => {
    if (e.button === 0) action();
  },
  onClick: (e: MouseEvent) => {
    e.stopPropagation();
    if (e.detail === 0) action();
  },
});

export function Dot({ tone, n, label }: { tone: 'bad' | 'warn'; n?: number; label: string }) {
  const c = tone === 'bad' ? 'bg-rose-600 text-white dark:bg-rose-500' : 'bg-amber-500 text-white';
  return n ? (
    <span
      class={`num min-w-5 rounded-full px-1.5 text-[11px] leading-5 font-semibold ${c}`}
      aria-label={`${n} ${label}`}
    >
      {n}
    </span>
  ) : (
    <span class={`size-2 rounded-full ${c}`} aria-label={label} />
  );
}

export const Count = ({ n }: { n: number }) => (
  <span class="num text-xs font-normal text-gray-500 dark:text-neutral-400">{n}</span>
);

export function Banner({
  tone,
  icon,
  title,
  help,
  children,
}: {
  tone: 'good' | 'warn' | 'bad';
  icon: string;
  title: string;
  /** The page behind the "?" (components/help.tsx). */
  help?: string;
  children: ComponentChildren;
}) {
  const t = {
    good: [
      'bg-white dark:bg-neutral-900 border-gray-200/70 dark:border-neutral-800',
      'bg-emerald-50 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-400',
    ],
    warn: [
      'bg-amber-50/60 dark:bg-amber-950/20 border-amber-200/80 dark:border-amber-900/50',
      'bg-amber-100 text-amber-700 dark:bg-amber-900/50 dark:text-amber-300',
    ],
    bad: [
      'bg-rose-50/60 dark:bg-rose-950/20 border-rose-200/80 dark:border-rose-900/50',
      'bg-rose-100 text-rose-700 dark:bg-rose-900/50 dark:text-rose-300',
    ],
  }[tone];
  return (
    <div class={`mb-6 flex items-start gap-4 rounded-xl border p-5 shadow-sm shadow-gray-900/[0.03] ${t[0]}`}>
      <div class={`grid size-10 shrink-0 place-items-center rounded-full ${t[1]}`}>
        <Icon name={icon} class="size-5" />
      </div>
      <div class="pt-0.5">
        <div class="flex items-center gap-2 text-[17px] font-semibold tracking-tight">
          {title}
          {help && <Help topic={help} about={title} />}
        </div>
        <div class="mt-0.5 flex flex-col text-sm text-gray-600 dark:text-neutral-400">{children}</div>
      </div>
    </div>
  );
}

// ---------- small pieces ----------
export function Kpi({
  label,
  value,
  hint,
  tone,
  onClick,
}: {
  label: string;
  value: string | number;
  hint: string;
  tone?: 'warn' | 'bad';
  onClick?: () => void;
}) {
  const Tag = onClick ? 'button' : 'div';
  return (
    <Tag
      onClick={onClick}
      class={`${card} px-5 py-4 text-left ${onClick ? 'transition-colors hover:border-gray-300 dark:hover:border-neutral-700' : ''}`}
    >
      <div class="flex items-center justify-between text-[13px] text-gray-500 dark:text-neutral-400">
        {label}
        {onClick && <Icon name="chevron" class="size-3.5 text-gray-300 dark:text-neutral-600" />}
      </div>
      <div
        class={`num mt-1 font-display text-3xl font-semibold tracking-tight ${tone === 'warn' && value ? 'text-amber-600 dark:text-amber-400' : tone === 'bad' ? 'text-rose-600 dark:text-rose-400' : ''}`}
      >
        {value}
      </div>
      <div class="mt-0.5 truncate text-xs text-gray-500 dark:text-neutral-400">{hint}</div>
    </Tag>
  );
}

export function SectionHead({
  title,
  note,
  children,
}: {
  title: string;
  note?: ComponentChildren;
  children?: ComponentChildren;
}) {
  return (
    <div class="mb-3 flex min-h-8 items-center justify-between gap-4">
      <h2 class="text-[17px] font-semibold tracking-tight">{title}</h2>
      {children ?? <span class="text-xs text-gray-500 dark:text-neutral-400">{note}</span>}
    </div>
  );
}

/** A page's title in the Advanced view, with an optional fact beside it and buttons on the right. */
export function PageHead({
  title,
  sub,
  children,
}: {
  title: string;
  sub?: ComponentChildren;
  children?: ComponentChildren;
}) {
  return (
    <div class="mb-[18px] flex min-h-8 items-center gap-3">
      <h1 class="text-xl font-semibold tracking-tight">{title}</h1>
      {sub && <span class="num text-[13px] text-gray-500 dark:text-neutral-400">{sub}</span>}
      {children && <div class="ml-auto flex gap-2">{children}</div>}
    </div>
  );
}
