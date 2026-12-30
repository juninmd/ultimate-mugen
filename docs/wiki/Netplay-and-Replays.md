# Netplay and Replays

**English** · [Português (BR)](pt-BR/Replays-Rede.md)

> 🇧🇷 O netplay usa rollback (GGRS): cada jogador roda a luta localmente, prevê o controle do adversário e corrige quando o controle real chega. Replays guardam só os controles de cada frame.

## Playing online (desktop)

Both players use the same build and the same characters and stage files. Each one opens UDP port 7000 (player 1) or 7001 (player 2), or the port given with `--port`.

```
ultimate-mugen --netplay 1 --peer <friend-ip>:7001 --chars kfm,kfm --stage dojo
ultimate-mugen --netplay 2 --peer <friend-ip>:7000 --chars kfm,kfm --stage dojo
```

| Flag | Meaning |
|---|---|
| `--netplay 1|2` | your side |
| `--peer ip:port` | the other player's address |
| `--port n` | local UDP port (default 7000 / 7001) |
| `--chars a,b` | character ids or names for P1 and P2 (same on both sides) |
| `--stage id` | stage id or name |
| `--delay n` | input delay in frames (default 2) |

The bottom of the screen shows the connection state and ping. Pause is disabled online.

## Playing online in the browser (rooms)

Menu **Online** → **Create room** shows a six-letter code and a **Share link** button (`?sala=CODE`). The friend opens the link (or **Join with code**), both pick a fighter and press **Ready**; the host draws a random stage and both fights start. After the fight both players return to the room for a rematch.

| Piece | Where | What it does |
|---|---|---|
| Room server | `server/signaling/` (Cloudflare Worker + one Durable Object per room) | Pairs two browsers and relays the WebRTC offer, answer and ICE candidates. Never sees game traffic. Two seats per room, 96 messages of up to 16 KiB per socket, rooms close after 10 minutes, only origins in `ALLOWED_ORIGINS` |
| Browser glue | `web/online.js` (`window.ume_online`) | Opens the room socket, builds the `RTCPeerConnection` (STUN only) with an unordered, no-retransmit `game` channel and a reliable `lobby` channel |
| GGRS socket | `src/web_online.rs` (`RtcSocket`) | `NonBlockingSocket` over the `game` channel, bincode-encoded GGRS messages (64 KiB decode limit) |
| Lobby | `src/app/online_lobby.rs`, `online_pick.rs`, `online_match.rs`, `online_note.rs` | Room screens, fighter pick, `pick`/`go` lobby notes, start through the same `begin_net_fight` as desktop netplay |

Only built-in fighters and stages are offered, so both browsers load the same content. There is no TURN relay: two players behind strict (symmetric) NATs cannot connect and see "no network path to the opponent".

Deploy the room server once: `cd server/signaling && npx wrangler deploy` (free Workers plan, SQLite-backed Durable Objects), then set the repository variable `UME_SIGNAL_URL` to `wss://<worker host>`; `scripts/build-web.sh` writes it into `index.html`. Without it the **Online** entry says the room server is not configured. Test locally with `npx wrangler dev --var "ALLOWED_ORIGINS:http://127.0.0.1:*"` and `node scripts/web/online-smoke.js web/dist ws://127.0.0.1:8787`; the smoke plays a full fight between two Chromium instances and fails on any desync.

## How rollback works here

- The whole fight state is `Match`. Saving a frame is `match.clone()`; character data (`CharDef`) is shared through `Arc`, so a snapshot only copies the moving parts.
- `ume_netplay::Rollback` answers the GGRS requests: save, load and advance. Only the newest frame returns presentation events (sounds, hit sparks), so rolled-back frames never replay a sound twice.
- `ume_netplay::checksum` hashes positions, states, life, power, variables, explods and projectiles. GGRS compares it between peers to detect desyncs.
- Inputs are one `u32` per player per frame (the same bits as local play).

## Spectators and netplay data in replays

A third connection type observes without contributing input:

```
ultimate-mugen --spectate --peer <host-ip>:7000 [--port 7002] [--chars a,b --stage id]
```

It builds a GGRS `SpectatorSession` (`PlayerType::Spectator`), renders the confirmed inputs from the host and never
sends local input; the overlay shows `SPECTATOR · ping · frames behind`.

Replays recorded online store the session configuration (`netplay`: side, peer, port, delay, rollback window, player
count, spectator flag) next to the inputs, so a desync can be reproduced with the same settings. When GGRS reports a
desync, the game writes `replays/desync-<unix>.json` with that config, the frame, `Match::checksum()` and the last 120
input frames. A desync report is a diagnostic, not a replay: the Replays menu never lists it (neither as a fight nor as
an unreadable file), so it does not look like a corrupted replay after a desync.

## Rules for deterministic content

- Never read real time (`Instant`, `now`) or random numbers from the operating system (`rand::random`, `rand::thread_rng`) during a tick; use the match's seeded PRNG.
- Floating-point calculations must run in deterministic mode (all target platforms use IEEE 754 with standard rounding).
- All collections whose iteration affects the simulation must have deterministic ordering (use `Vec` or sorted keys, never direct iteration over a raw `HashSet`/`HashMap`).

## Binary format (`ume_netplay::Replay`)

A raw stream of recorded inputs:

| Field | Type |
|---|---|
| magic | `UMRP` |
| version | `u32` (1) |
| players | `u32` |
| metadata count, then key/value strings | `u32` length + UTF-8 |
| frame count | `u32` |
| runs | `u32` repeat count + one `u32` input per player |

Equal consecutive frames are stored once, so held buttons cost almost nothing.

The reader rejects incomplete or overlong frame runs, trailing bytes, files larger than 129 MiB, decoded input streams larger than 64 MiB and more than 16,384 metadata entries. The writer returns an error when player counts, frame data or metadata exceed these limits. The encoded size allows a worst-case run per frame while decoded frames remain capped at 64 MiB.

```rust
let mut rec = Replay::new(2);
rec.meta.push(("p1".into(), "kfm".into()));
rec.push(&[p1_bits, p2_bits]);
std::fs::write("fight.umr", rec.to_bytes().expect("valid replay size"))?;
```

## Saved replays in the game (`replays/`)

Every finished fight is archived automatically to `replays/` beside the executable as a small JSON file
(`<label>-<unix-time>.umr.json`). The menu entry **Replays** lists them newest first.

| Field | Meaning |
|---|---|
| `format` / `version` | `ultimate-mugen-replay` / `1`; a different version is refused with a clear message |
| `label`, `saved_at` | name shown in the browser and the Unix timestamp (sorted by it) |
| `mode` | `Arcade`, `Cpu`, `Versus`, `Training`, `Watch`, `TeamSeq`, `TeamSimul`, `TeamTag` |
| `chars`, `stage`, `palettes` | fighter ids, stage id and the palette of each side |
| `seed` | initial RNG seed of the match (replays restore it before the first tick) |
| `teams`, `simul`, `tag` | team line-ups by fighter id (team modes) |
| `rules` | rounds, round time, life %, single round, pushbox, shared team life, game speed |
| `inputs` | run-length encoded input stream: `slots`, then `count` + one input per slot per run |

Replay decoding bounds files to 16 MiB, 500,000 runs and 2,000,000 total frames to keep malformed or corrupt streams from allocating unbounded memory. Desync reports (`desync-*.json`) in `replays/` are preserved without being listed as corrupt replays.

Replaying feeds the recorded inputs through `Pilot::Replay`; the simulation is deterministic, so the fight is
rebuilt exactly. A round-trip test records 1200 ticks, reloads the file and compares the final state checksum
(`cargo test -p ume-engine --test it replay_roundtrip::`).

## Replay browser quick search

Press `/` or click the search box at the top of the Replays screen to filter the list live. The search matches the replay label, mode, fighter names and ids (including team members), and stage name and id; every typed word must match some field, ignoring case and accents. `Esc` clears the search (press it again to leave), `Enter` keeps the filter, and the box shows how many replays match (`shown/total`). Selecting, renaming or deleting acts on the filtered list. Code: `src/app/replay_browser/filter.rs`.

Browser keys:

| Key | Action |
|---|---|
| `/` | search by name, fighter, stage or mode |
| ↑ / ↓, Enter | pick and play |
| R | rename (Enter confirms, Esc cancels) |
| Delete (twice) | delete the selected file |
| S | toggle sorting between date and name |
| G | spar the selected replay as a ghost |
| Esc | back to the menu |

Playback keys:

| Key | Action |
|---|---|
| Space / Start / OK | pause and resume |
| 1 / 2 / 4 | playback speed 1x, 2x, 4x |
| `.` while paused | advance one frame |
| ← / → | seek back / forward 1 second (60 frames) |
| R | restart from frame 0 |
| Esc / Back | leave the replay and return to the browser |

### Transport bar and seeking

During a replay the bottom of the screen holds a transport bar with a gold progress timeline showing the current
frame and elapsed/total time, plus clickable and tappable controls: Play/Pause, 1x/2x/4x, Step, Restart and Exit.
Click or drag the timeline (or press ← / → for one second) to seek to any frame. Forward seeks step the running
replay toward the target at a capped number of ticks per frame; backward seeks rebuild from the recorded inputs and
re-simulate in silence in the same bounded increments, with the stage BGM left playing instead of restarting, so
dragging never freezes the frame and the state still matches linear playback (the tour asserts the same final state
hash after seeking and playing to the end). At the last recorded frame playback stops and shows **REPLAY ENDED** with Restart
and Exit buttons instead of feeding neutral inputs. Gamepad and touch parity: `Start`/`OK` toggles pause and
`Back` leaves the replay. Code: `src/app/replay_transport.rs` and `src/app/replay_seek.rs`.

The folder keeps the newest 64 files; older ones are pruned when a new replay is saved. Files that cannot be read
(for example, recorded by another build) are listed with the reason instead of failing silently. On the web build the
same list is kept in `localStorage` (`ume.ultimate-mugen.replays`).

## Ghost sparring

Select any 1v1 replay (CPU or Versus) in the **Replays** screen and press **G** (or click **Spar ghost**) to fight the
recording live instead of watching it. The match keeps the replay's fighters, stage, seed and rules; you control P1
while the recorded P2 plays its exact inputs back through `Pilot::Replay`. A **GHOST** badge on P2's HUD panel shows
the tape progress (`frame/total`) and the P2 tag reads **GHOST**; when the tape ends the ghost stays neutral and the HUD
announces **GHOST TAPE ENDED**. The spar is a normal live match and is archived as a new replay when it finishes, and
**Results** offers **Spar again** to retry against the same tape. Team, training, watch and networked replays are
rejected with a message. `Esc` from a ghost fight returns to the Replays screen. Code: `src/app/ghost.rs`,
`src/fight/hud/ghost.rs`, `src/session/pilot_bits.rs`.
