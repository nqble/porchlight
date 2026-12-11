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
