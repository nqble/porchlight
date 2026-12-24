// Tests for ui/src/data/alert-target.ts, run by `npm test`: every "What to do" has somewhere to go.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { alertTarget } from '../src/data/alert-target.ts';

const devices = [{ mac: 'AA:00:00:00:00:01' }];

test('an alert about a known device opens that device', () => {
  assert.deepEqual(alertTarget({ kind: 'risky-ports', mac: devices[0].mac }, devices), { mac: devices[0].mac });
});

test('an alert about something that is not in the device list opens the page about it', () => {
  // a copy of the Wi-Fi is a transmitter, not a device; an unknown address has no device either
  assert.deepEqual(alertTarget({ kind: 'rogue-wifi', mac: 'DE:AD:BE:00:00:01' }, devices), { page: 'wifi' });
  assert.deepEqual(alertTarget({ kind: 'dhcp-rogue', mac: '192.168.1.66' }, devices), { page: 'router' });
  assert.deepEqual(alertTarget({ kind: 'dns-changed', mac: null }, devices), { page: 'internet' });
  // the device was forgotten since
  assert.deepEqual(alertTarget({ kind: 'risky-ports', mac: 'GONE' }, devices), { page: 'alerts' });
});
