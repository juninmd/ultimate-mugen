import { test } from 'node:test';
import assert from 'node:assert/strict';
import { MAX_MESSAGES, MAX_MESSAGE_BYTES, freeRole, originAllowed, parseClientMessage, validCode } from '../server/signaling/src/room.mjs';

test('room codes are six unambiguous characters', () => {
  assert.ok(validCode('K7Q2XM'));
  for (const bad of ['K7Q2X', 'K7Q2XMM', 'k7q2xm', 'K7Q2X0', 'K7Q2XI', '../ABC', '', null, 42]) assert.ok(!validCode(bad), String(bad));
});

test('only listed origins may open a socket', () => {
  const allowed = 'https://juninmd.github.io, http://127.0.0.1:*';
  assert.ok(originAllowed('https://juninmd.github.io', allowed));
  assert.ok(originAllowed('http://127.0.0.1:8080', allowed));
  assert.ok(!originAllowed('https://juninmd.github.io.evil.com', allowed));
  assert.ok(!originAllowed('http://127.0.0.1:8080.evil.com', allowed));
  assert.ok(!originAllowed('http://127.0.0.1:', allowed));
  assert.ok(!originAllowed('http://127.0.0.1:0', allowed));
  assert.ok(!originAllowed('http://127.0.0.1:65536', allowed));
  assert.ok(!originAllowed('http://127.0.0.1:99999', allowed));
  assert.ok(!originAllowed('http://127.0.0.1:08080', allowed));
  assert.ok(originAllowed('http://127.0.0.1:65535', allowed));
  assert.ok(!originAllowed('https://evil.com', allowed));
  assert.ok(!originAllowed(null, allowed));
  assert.ok(!originAllowed('https://juninmd.github.io', ''));
});

test('a room holds one host and one guest', () => {
  assert.equal(freeRole([]), 0);
  assert.equal(freeRole([0]), 1);
  assert.equal(freeRole([1]), 0, 'a new player takes the seat the host left');
  assert.equal(freeRole([0, 1]), undefined);
});

test('only signal envelopes are relayed, within the size and count budget', () => {
  assert.deepEqual(parseClientMessage(JSON.stringify({ t: 'signal', d: { sdp: 'x' }, extra: 1 }), 0), { relay: '{"t":"signal","d":{"sdp":"x"}}' });
  assert.ok(parseClientMessage('{"t":"hello"}', 0).error);
  assert.ok(parseClientMessage('{"t":"signal"}', 0).error);
  assert.ok(parseClientMessage('not json', 0).error);
  assert.ok(parseClientMessage(new ArrayBuffer(4), 0).error);
  assert.ok(parseClientMessage(JSON.stringify({ t: 'signal', d: 'x'.repeat(MAX_MESSAGE_BYTES) }), 0).error);
  assert.ok(parseClientMessage('{"t":"signal","d":1}', MAX_MESSAGES).error);
});
