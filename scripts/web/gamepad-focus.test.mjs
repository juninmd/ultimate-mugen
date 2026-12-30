import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const source = fs.readFileSync(new URL('../../web/gamepad.js', import.meta.url), 'utf8');

class Events {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn) { const list = this.listeners.get(type) || []; list.push(fn); this.listeners.set(type, list); }
  fire(type, event = { type }) { for (const fn of this.listeners.get(type) || []) fn(event); }
}

class FakeEvent {
  constructor(type, init = {}) { this.type = type; Object.assign(this, init); }
}

function load({ pad }) {
  const window = new Events();
  const document = new Events();
  document.hidden = false;
  document.getElementById = (id) => (id === 'glcanvas' ? { dispatchEvent() {} } : null);
  const navigator = { getGamepads: () => [pad] };
  vm.runInNewContext(source, { window, document, navigator, MouseEvent: FakeEvent, KeyboardEvent: FakeEvent, PointerEvent: FakeEvent });
  return { window, document };
}

const pressed = (buttons) => ({ connected: true, id: 'Pad', axes: [], buttons: buttons.map((pressed) => ({ pressed })) });
const START = 9;
const SELECT = 8;
const L3 = 10;
const R3 = 11;
const SQUARE = 2;
const SPECIAL = 2048;
const SUPER = 2048 | 4096;
const AWAKEN = 16384;
const CHARGE = 1024;

const only = (...ids) => {
  const buttons = Array(16).fill(0);
  for (const id of ids) buttons[id] = 1;
  return pressed(buttons);
};

test('a button held when the page blurs does not stay pressed', () => {
  const { window } = load({ pad: pressed([0, 0, 1, 0, 0, 0, 0, 0, 0, 1]) });
  assert.equal(window.ume_gp_state(0), 128 | SPECIAL, 'square and start while the page is active');
  window.fire('blur');
  assert.equal(window.ume_gp_state(0), 0, 'the pad is ignored while another window has focus');
  window.fire('focus');
  assert.equal(window.ume_gp_state(0), 128 | SPECIAL, 'pressing again after coming back works');
});

test('a hidden tab reads no gamepad input', () => {
  const { window, document } = load({ pad: pressed([0, 0, 0, 0, 0, 0, 0, 0, 0, 1]) });
  assert.equal(window.ume_gp_state(0), SPECIAL);
  document.hidden = true;
  assert.equal(window.ume_gp_state(0), 0, 'a background tab never fights on its own');
});

test('Start, Select, L3 and R3 match the native pad_bits contract', () => {
  const bits = (...ids) => load({ pad: only(...ids) }).window.ume_gp_state(0);
  assert.equal(bits(START), SPECIAL, 'Start triggers Special');
  assert.equal(bits(SELECT), AWAKEN, 'Select triggers Awaken / Tag');
  assert.equal(bits(START, SELECT), SUPER, 'Start + Select triggers Super');
  assert.equal(bits(L3, R3), AWAKEN, 'L3 + R3 triggers Awaken');
  assert.equal(bits(R3), CHARGE, 'R3 triggers Charge');
  assert.equal(bits(L3), 0, 'L3 alone is unused');
  assert.equal(bits(SELECT, R3), AWAKEN | CHARGE, 'Select and R3 combine');
});

test('disconnected pads stay ignored', () => {
  const { window } = load({ pad: { connected: false, id: 'Pad', axes: [], buttons: [{ pressed: true }] } });
  assert.equal(window.ume_gp_count(), 0);
  assert.equal(window.ume_gp_state(0), 0);
  assert.equal(window.ume_gp_name(0), '');
});
