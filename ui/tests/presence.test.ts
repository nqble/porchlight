// Tests for ui/src/data/presence.ts, run by `npm test`: what the scans say about when a device was on.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { deviceStats, offGaps, presence } from '../src/data/presence.ts';

const MIN = 60_000;
const PHONE = 'AA:00:00:00:00:01';
type Data = Parameters<typeof presence>[0];

/** Scans at these minutes from `start`, each with whether the phone answered. This PC is in every one. */
function data(start: number, scans: [minute: number, phone: boolean][], scanMinutes = 15, slowestScanMinutes = 15) {
  return {
    settings: { scanMinutes },
    slowestScanMinutes,
    devices: ['THIS-PC', PHONE].map((mac) => ({ mac, firstSeen: start - 1 })),
    scans: scans.map(([m, on]) => ({ t: start + m * MIN, macs: on ? ['THIS-PC', PHONE] : ['THIS-PC'] })),
  } as unknown as Data;
}

test('nothing is claimed about the time the PC was off', () => {
  // it left in the evening, the PC slept 14 hours, it was on in the morning and left at minute 1000
  const evening: [number, boolean][] = [
    [0, true],
    [15, true],
    [30, false],
    [45, false],
  ];
  const morning: [number, boolean][] = [
    [900, true],
    [915, true],
    [930, false],
    [945, false],
  ];
  const leaves = presence(data(Date.now() - 1000 * MIN, [...evening, ...morning])).events;
  assert.deepEqual(
    leaves.map((e) => [e.type, e.was]),
    [
      ['leave', undefined],
      ['leave', undefined],
    ],
    'nobody saw it arrive, so how long it was on is not known',
  );
});

test('time on the Wi-Fi does not depend on the scan interval picked since', () => {
  const start = Date.now() - 5 * 60 * MIN;
  const scans = Array.from({ length: 21 }, (_, i): [number, boolean] => [i * 15, true]);
  for (const every of [5, 15]) {
    const { online } = deviceStats(PHONE, presence(data(start, scans, every)));
    assert.equal(online / MIN, 300 + every, `scans every ${every} minutes now`);
  }
});

test('hourly scans stay whole after a shorter interval is picked', () => {
  const start = Date.now() - 5 * 60 * MIN;
  const p = presence(
    data(
      start,
      Array.from({ length: 6 }, (_, i): [number, boolean] => [i * 60, true]),
      15,
      60,
    ),
  );
  assert.deepEqual(offGaps(p, start, start + 300 * MIN), []);
});
