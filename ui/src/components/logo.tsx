// The Porchlight mark (a house at night with its door lit), drawn inline so it stays sharp at any size.
// The same drawing as assets/logo/logo.svg; change both together (tools/make-icons.mjs makes the app icons from it).
export function Logo({ class: cls = 'size-10' }: { class?: string }) {
  return (
    <svg viewBox="48 48 928 928" class={cls} role="img" aria-label="Porchlight">
      <defs>
        <linearGradient id="pl-night" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stop-color="#312e81" />
          <stop offset="1" stop-color="#1e1b4b" />
        </linearGradient>
        <radialGradient id="pl-glow" cx="512" cy="700" r="360" gradientUnits="userSpaceOnUse">
          <stop offset="0" stop-color="#fbbf24" stop-opacity="0.5" />
          <stop offset="0.55" stop-color="#fbbf24" stop-opacity="0.12" />
          <stop offset="1" stop-color="#fbbf24" stop-opacity="0" />
        </radialGradient>
        <clipPath id="pl-tile">
          <rect x="48" y="48" width="928" height="928" rx="208" />
        </clipPath>
      </defs>
      <rect x="48" y="48" width="928" height="928" rx="208" fill="url(#pl-night)" />
      <circle cx="512" cy="700" r="360" fill="url(#pl-glow)" clip-path="url(#pl-tile)" />
      <path
        d="M212 486 L512 236 L812 486"
        fill="none"
        stroke="#e0e7ff"
        stroke-width="64"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
      <path
        d="M290 430 V790 H734 V430"
        fill="none"
        stroke="#e0e7ff"
        stroke-width="64"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
      <path d="M442 822 V636 a70 70 0 0 1 140 0 V822 Z" fill="#fbbf24" />
    </svg>
  );
}

/** GitHub's own mark, for the link to the repository. */
export function GitHubMark({ class: cls = 'size-5' }: { class?: string }) {
  return (
    <svg viewBox="0 0 16 16" fill="currentColor" class={cls} aria-hidden="true">
      <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z" />
    </svg>
  );
}
