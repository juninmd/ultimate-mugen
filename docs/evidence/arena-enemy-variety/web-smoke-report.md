# Power Arena enemy variety: web evidence

Build: `scripts/build-web.sh`, headless Chromium (Playwright), query `e2e=god&p1=kaito&modo=arena&luta=1&inimigos=100&time=<squad>`.

| Build | Squad | Enemies on field | Enemy kinds | Most copies of one kind | wasm memory |
|---|---|---|---|---|---|
| master | 3 | 12 | 3 | 4 | 898-1003 MB |
| this PR | 1 | 12 | 10 | 2 | 1542 MB |
| this PR | 3 | 12 | 8 | 2 | 1311-1591 MB |
| this PR | 5 | 12 | 6 | 2 | 1564 MB |

- `node scripts/web/arena-swarm-smoke.js web/dist`: `ARENA SWARM OK 3 vs 100, 8 enemy kinds (max 2 copies), tick 906`
- `ARENA_MOBILE=1 node scripts/web/arena-swarm-smoke.js web/dist`: `ARENA SWARM OK 3 vs 100, 8 enemy kinds (max 2 copies), tick 901`
- `node scripts/web/smoke.js web/dist`: `WEB SMOKE OK`

Native arena tour (`UME_SHOTS_ONLY=arena`, 600 frames, squad 3, atlas 4096):

| Slots | Distinct enemies | step avg | draw avg | atlas resets | upload |
|---|---|---|---|---|---|
| 12 | 3 | 0.50 ms | 0.45 ms | 1 | 135 KB/frame |
| 12 | 8 | 1.04 ms | 0.68 ms | 1 | 245 KB/frame |
| 16 | 8 | 1.17 ms | 0.81 ms | 1 | 425 KB/frame |
| 16 | 13 | 1.09 ms | 0.56 ms | 1 | 240 KB/frame |

Mobile profile (`UME_ATLAS=2048`, 8 slots): 3 distinct 0.59/1.16 ms, 5 distinct 0.54/0.83 ms, 1 atlas reset each.
