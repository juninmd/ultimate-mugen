# Room server (signaling)

Cloudflare Worker that pairs two browsers for online play. One Durable Object per room code relays the WebRTC offer, answer and ICE candidates; fight traffic goes peer to peer and never reaches this server.

- `GET /room/<CODE>` upgrades to a WebSocket. `CODE` is six characters from `A-H J-N P-Z 2-9`.
- The first socket is the host (`{"t":"hello","role":0}`), the second the guest; both then get `{"t":"peer"}`.
- Clients send `{"t":"signal","d":...}`; the other side receives the same envelope. Anything else closes the socket (1008).
- Limits: two seats, 96 messages of up to 16 KiB per socket, room closed 10 minutes after the first join, `Origin` must match `ALLOWED_ORIGINS` (comma list, `http://127.0.0.1:*` allows any port).

Deploy: `npx wrangler deploy`, then set the repository variable `UME_SIGNAL_URL` to `wss://<worker host>`. Local: `npx wrangler dev --var "ALLOWED_ORIGINS:http://127.0.0.1:*"`. Unit tests: `node --test scripts/signaling-room.test.mjs`.
