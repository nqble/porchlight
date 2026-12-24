// Calendar days for the weekly charts, and the hours a device is usually on. A day is 23 or 25 hours long when the
// clocks change, so days are counted on the calendar here and never as 24 hours. No imports, so ui/tests/ can run it.

export const MIN = 60_000;
export const HOUR = 60 * MIN;
export const DAY = 24 * HOUR;

/** One calendar day: from its midnight to the next. */
export interface Day {
  start: number;
  end: number;
}

/** Midnight at the start of the day `offset` days from the one `t` is in. */
export function midnight(t: number, offset = 0) {
  const d = new Date(t);
  d.setHours(0, 0, 0, 0);
  d.setDate(d.getDate() + offset);
  return d.getTime();
}

/** Today and the 6 days before it, oldest first. */
export const lastWeek = (now: number): Day[] =>
  Array.from({ length: 7 }, (_, i) => ({ start: midnight(now, i - 6), end: midnight(now, i - 5) }));

/** Which of these days `t` is in, or -1. */
export const dayIndex = (t: number, days: Day[]) => days.findIndex((d) => t >= d.start && t < d.end);

/** When this hour of the day begins, or null when the clocks skipped it. */
export function hourStart(day: Day, hour: number) {
  const d = new Date(day.start);
  d.setHours(hour);
  return d.getHours() === hour ? d.getTime() : null;
}

/** Where `t` falls on a midnight-to-midnight axis (0 to 1), by the clock on the wall so it lines up with the hour
 *  labels. Times outside the day land on its edges. */
export function clockShare(t: number, day: Day) {
  if (t <= day.start) return 0;
  if (t >= day.end) return 1;
  const d = new Date(t);
  return (d.getHours() * 60 + d.getMinutes() + d.getSeconds() / 60) / (24 * 60);
}

/** The longest run of hours with a share of at least half, as [first hour, hour it ends]. It may pass midnight
 *  ([22, 2]); [0, 24] is the whole day. */
export function usualHours(shares: number[]): [number, number] | null {
  const on = (h: number) => shares[h % 24] >= 0.5;
  if (shares.every((_, h) => on(h))) return [0, 24];
  let best: [number, number] | null = null,
    longest = 0;
  for (let start = 0; start < 24; start++) {
    if (!on(start) || on(start + 23)) continue; // only where a run begins
    let length = 1;
    while (on(start + length)) length++;
    if (length > longest) {
      longest = length;
      best = [start, (start + length) % 24];
    }
  }
  return best;
}

export const fmtHour = (h: number) => (h === 0 ? '12 AM' : h === 12 ? 'Noon' : `${h % 12} ${h < 12 ? 'AM' : 'PM'}`);
