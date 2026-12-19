export const CODE = /^[A-HJ-NP-Z2-9]{6}$/;
export const MAX_MESSAGE_BYTES = 16 * 1024;
export const MAX_MESSAGES = 96;
export const ROOM_SECONDS = 600;

export function validCode(code) {
  return typeof code === 'string' && CODE.test(code);
}

function wildcardPortMatches(origin, rule) {
  const prefix = rule.slice(0, -1);
  if (!origin.startsWith(prefix)) return false;
  const port = origin.slice(prefix.length);
  return /^[1-9]\d{0,4}$/.test(port) && Number(port) <= 65535;
}

export function originAllowed(origin, allowed) {
  if (typeof origin !== 'string' || !origin) return false;
  return String(allowed || '')
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
    .some((rule) => (rule.endsWith(':*') ? wildcardPortMatches(origin, rule) : origin === rule));
}

export function freeRole(taken) {
  return [0, 1].find((r) => !taken.includes(r));
}

export function parseClientMessage(text, sent) {
  if (typeof text !== 'string') return { error: 'binary frames are not accepted' };
  if (text.length > MAX_MESSAGE_BYTES) return { error: 'message too large' };
  if (sent >= MAX_MESSAGES) return { error: 'too many messages' };
  let msg;
  try {
    msg = JSON.parse(text);
  } catch {
    return { error: 'invalid JSON' };
  }
  if (!msg || msg.t !== 'signal' || msg.d === undefined) return { error: 'unknown message' };
  return { relay: JSON.stringify({ t: 'signal', d: msg.d }) };
}
