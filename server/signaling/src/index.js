import { DurableObject } from 'cloudflare:workers';
import { ROOM_SECONDS, freeRole, originAllowed, parseClientMessage, validCode } from './room.mjs';

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const match = url.pathname.match(/^\/room\/([^/]+)$/);
    if (!match) return new Response('ultimate-mugen signaling', { status: url.pathname === '/' ? 200 : 404 });
    if (request.headers.get('Upgrade') !== 'websocket') return new Response('expected websocket', { status: 426 });
    if (!originAllowed(request.headers.get('Origin'), env.ALLOWED_ORIGINS)) return new Response('origin not allowed', { status: 403 });
    const code = match[1];
    if (!validCode(code)) return new Response('invalid room code', { status: 400 });
    return env.ROOMS.get(env.ROOMS.idFromName(code)).fetch(request);
  },
};

export class Room extends DurableObject {
  async fetch() {
    const taken = this.ctx.getWebSockets().map((ws) => ws.deserializeAttachment()?.role);
    const role = freeRole(taken);
    if (role === undefined) return new Response('room full', { status: 409 });
    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.ctx.acceptWebSocket(server);
    server.serializeAttachment({ role, sent: 0 });
    server.send(JSON.stringify({ t: 'hello', role }));
    if (taken.length === 1) for (const ws of this.ctx.getWebSockets()) ws.send(JSON.stringify({ t: 'peer' }));
    if ((await this.ctx.storage.getAlarm()) === null) await this.ctx.storage.setAlarm(Date.now() + ROOM_SECONDS * 1000);
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws, text) {
    const state = ws.deserializeAttachment();
    const out = parseClientMessage(text, state.sent);
    if (out.error) {
      ws.close(1008, out.error);
      return;
    }
    ws.serializeAttachment({ ...state, sent: state.sent + 1 });
    for (const other of this.ctx.getWebSockets()) if (other !== ws) other.send(out.relay);
  }

  async webSocketClose(ws) {
    for (const other of this.ctx.getWebSockets()) if (other !== ws) other.send(JSON.stringify({ t: 'left' }));
  }

  async alarm() {
    for (const ws of this.ctx.getWebSockets()) ws.close(1000, 'room expired');
  }
}
