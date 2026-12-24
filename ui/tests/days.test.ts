// Tests for ui/src/data/days.ts, run by `npm test` in a time zone whose clocks change: forward on March 8 and back on
// November 1, 2026.
process.env.TZ = 'America/New_York';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { clockShare, dayIndex, hourStart, lastWeek, midnight, usualHours } from '../src/data/days.ts';

const HOUR = 3_600_000;
const at = (month: number, day: number, hour = 0, minute = 0) => new Date(2026, month - 1, day, hour, minute).getTime();
/** 24 shares, 1 at the given hours. */
const onAt = (...hours: number[]) => Array.from({ length: 24 }, (_, h) => (hours.includes(h) ? 1 : 0));

test('every day of the week starts at midnight, also across a clock change', () => {
  for (const now of [at(3, 10, 0, 30), at(3, 10, 23, 30), at(11, 3, 0, 30), at(11, 3, 23, 30)]) {
    const days = lastWeek(now);
    assert.equal(days.length, 7);
    assert.equal(dayIndex(now, days), 6);
    days.forEach((d, i) => {
      assert.equal(new Date(d.start).getHours(), 0);
      if (i) assert.equal(d.start, days[i - 1].end);
    });
  }
});

test('days are 23 and 25 hours long when the clocks change', () => {
  const length = (t: number) => (midnight(t, 1) - midnight(t)) / HOUR;
  assert.deepEqual([length(at(3, 8, 12)), length(at(11, 1, 12)), length(at(11, 2, 12))], [23, 25, 24]);
});

test('a scan late in the evening of a long day belongs to that day', () => {
  const days = lastWeek(at(11, 3, 12));
  assert.equal(new Date(days[dayIndex(at(11, 1, 23, 30), days)].start).getDate(), 1);
  assert.equal(dayIndex(days[0].start - 1, days), -1);
});

test('times line up with the hour labels', () => {
  const [spring, fall] = [lastWeek(at(3, 8, 20))[6], lastWeek(at(11, 1, 20))[6]];
  assert.equal(clockShare(at(3, 8, 18), spring), 0.75);
  assert.equal(clockShare(at(11, 1, 18), fall), 0.75);
  assert.equal(clockShare(fall.start - HOUR, fall), 0);
  assert.equal(clockShare(fall.end, fall), 1);
});

test('the hour the clocks skip has no start', () => {
  const spring = lastWeek(at(3, 8, 20))[6];
  assert.equal(hourStart(spring, 2), null);
  assert.equal(hourStart(spring, 3), at(3, 8, 3));
});

test('usual hours join across midnight', () => {
  assert.deepEqual(usualHours(onAt(22, 23, 0, 1)), [22, 2]);
  assert.deepEqual(usualHours(onAt(8, 9, 10, 23, 0)), [8, 11]);
  assert.deepEqual(usualHours(onAt(21, 22, 23)), [21, 0]);
  assert.deepEqual(usualHours(onAt(0, 1)), [0, 2]);
});

test('usual hours: never, always, and all but one hour', () => {
  assert.equal(usualHours(onAt()), null);
  assert.deepEqual(usualHours(Array(24).fill(0.5)), [0, 24]);
  assert.deepEqual(usualHours(Array.from({ length: 24 }, (_, h) => (h === 5 ? 0 : 1))), [6, 5]);
});
