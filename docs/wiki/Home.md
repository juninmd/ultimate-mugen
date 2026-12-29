# Ultimate MUGEN Wiki

**English** · [Português (BR)](pt-BR/Home.md)

A guide for players and creators who want to customize the engine: install, configure, create fighters, stages and scripts.

| Page | Audience | Covers |
|---|---|---|
| [Installation](Installation.md) | Players | Download, build, run on desktop, browser and phone |
| [Automatic updates](Auto-Update.md) | Players | Self-update from GitHub releases, opt-outs and CLI flags |
| [Configuration and controls](Configuration.md) | Players | `.cfg` file, command-line flags, environment variables, controls |
| [Content pack](Content-Pack.md) | Players, developers | Where the original fighters live and how to play with M.U.G.E.N characters only |
| [Adding M.U.G.E.N content](MUGEN-Content.md) | Players | Install `.def`/`.zip` characters and stages, and validate them |
| [GitHub marketplace](Marketplace.md) | Players | Install characters, stages and music from any GitHub repository |
| [3D Arena](Arena-3D.md) | Players | Any fighter on a free movement ring, with two cameras |
| [3D fighters (prototype)](Model3D.md) | Contributors | Isolated glTF skeletal fighter drawn on the 2D fight plane |
| [Story mode](Story-Mode.md) | Players | Five scrolling stages, waves, bosses, cutscenes and health carry-over |
| [Stage objects](Stage-Objects.md) | Players, creators | Breakable crates, barrels and cars, food pickups, bonus rounds and their TOML data |
| [Audio](Audio.md) | Players & Creators | Character sounds, music per stage, formats and panning |
| [Character select](Character-Select.md) | Players | Select screen, portraits, teams and shortcuts |
| [Game modes](Game-Modes.md) | Players | Arcade, teams (Sequence, Parallel, Tag) and their rules |
| [In-fight Easter Eggs](Easter-Eggs.md) | Players | Secret combat milestones, stage cameos, and lore matchup interactions |
| [Universe and Lore](Lore.md) | Players & Creators | Cosmology, factions, energy systems and the Great Convergence |
| [Character Dossiers](Characters.md) | Players & Creators | Roster bios, portraits, moves, rivalries and home stages |
| [Compatibility decisions](Compatibility-Decisions.md) | Creators | Features the engine rejects by design and why |
| [Format coverage](Format-Coverage.md) | Creators | Status of SFF, SND, AIR, ACT, DEF and screenpack support |
| [Lua scripts](Lua-Scripts.md) | Creators | What Lua in M.U.G.E.N packs does and the Lua-free alternatives |
| [Route files](Route-Files.md) | Creators | Arcade routes and unlock rules in TOML |
| [Make a character (quick start)](Make-a-Character.md) | Creators | A working fighter in ten lines, inherited from another one |
| [Fighter forge](Fighter-Forge.md) | Creators | A new fighter from scratch: one spec to shot list, art checks and the full UMF |
| [Creating a UMF character](UMF-Character.md) | Creators | Full reference: every field of a fighter in a single JSON |
| [Passives](Passives.md) | Creators | Rage, ability stacks and regeneration, data-driven |
| [Awakenings](Awakenings.md) | Players & Creators | One transformation per fighter: element, emblem, bonus and how to declare it |
| [Unleashed Potential](Unleashed-Potential.md) | Players | Generic transformation for imported characters: Potential, then Fury |
| [Signature](Signature.md) | Creators | Per-fighter signature meter with tiers, declared in JSON |
| [Kit Inputs](Kit-Inputs.md) | Players | Per-archetype charge and 360° inputs for native fighters |
| [Arcade choices](Arcade-Choices.md) | Players | Questions between the fights that change the final battle and the ending |
| [Nemesis](Nemesis.md) | Players | The fighter who beats you comes back stronger in Arcade and Story |
| [Rivalries](Rivalries.md) | Creators | Per-matchup round-start lines and attack bonus, declared in JSON |
| [Replay Camera](Replay-Camera.md) | Players | Cinematic framing for replays: zooms on close fights, leans toward attacks |
| [Photo Mode](Photo-Mode.md) | Players | Free camera, filters and clean PNG capture on a paused fight or replay |
| [Combo Trials](Combo-Trials.md) | Players | Seven combo goals in training, saved per fighter |
| [Match Mutators](Mutators.md) | Creators | Per-match rule changes; gravity is the first mutator |
| [Standing Hits](Standing-Hits.md) | Players, Creators | Light hits push back without knocking down; threshold by life % |
| [Rush Cancel](Rush-Cancel.md) | Players & Creators | Spend meter to cancel a connected move, Overdrive and the presentation |
| [Super Jump](Super-Jump.md) | Players & Creators | Down then up jumps 3 to 10 times higher and farther, by Strength |
| [Technique scenes](Technique-Scenes.md) | Players & Creators | Full-screen scenes for famous techniques and transformations, and how to get one |
| [Combo Tiers](Combo-Tiers.md) | Players & Creators | Combo badges, energy notch, air dashes and bounces |
| [Bleach-inspired kits](Bleach-Inspired-Kits.md) | Players | Abilities inspired by Bleach in three native fighters |
| [Effect frames](Effects.md) | Creators | Projectile and spark effects |
| [Cinematic cameras](Cinematic-Cameras.md) | Creators | Intro and victory camera shots (TOML) |
| [CNS scripts](CNS-Scripts.md) | Creators | States, controllers, triggers and commands |
| [AssertSpecial flags](AssertSpecial.md) | Creators | All 77 Ikemen flags and what each one does |
| [Red life, dizzy and guard points](Life-Systems.md) | Creators | RedLife, DizzyPoints, GuardPoints, states 5300/5400 and HitDef defaults |
| [Screenpacks](Screenpacks.md) | Creators | Menu and HUD screenpack support |
| [Screenpack study](Screenpack-Study.md) | Creators | Screenpack differentials and what the engine adopted |
| [Sprite atlas import](Sprite-Atlas-Import.md) | Creators | Turn a sprite sheet into a fighter |
| [Dev tools](Dev-Tools.md) | Contributors | Rust build and audit tools (`ume-tools`) |
| [Roster audit](Roster-Audit.md) | Developers | Fight every character and stage and read a severity report |
| [Sprite toolkit](Sprite-Toolkit.md) | Creators | Slice sheets, palette variants, auto collision boxes |
| [Move generator](Move-Generator.md) | Creators | TOML to AIR, CNS, CMD and Statedef -1 |
| [Combo strings](Combo-Strings.md) | Creators | Signature three-part strings per native fighter |
| [ZSS scripts](ZSS.md) | Creators | Ikemen ZSS state scripts |
| [Ikemen extensions](Ikemen-Extensions.md) | Creators | Ikemen GO controllers and triggers the engine accepts |
| [Make a stage (quick start)](Make-a-Stage.md) | Creators | A stage from a `.def` file, story arena data, and what still needs code |
| [Creating stages](Stages.md) | Creators | Full reference: M.U.G.E.N `.def` stages and native stages |
| [Architecture](Architecture.md) | Developers | Crate map, dependency direction, where new code goes |
| [Contributing](https://github.com/juninmd/ultimate-mugen/blob/master/CONTRIBUTING.md) | Contributors | Build, checks, rules and pull request flow |
| [Extension points](Extension-Points.md) | Creators, Contributors | Which file defines each kind of content and whether it needs Rust |
| [Architecture decisions](adr/README.md) | Contributors | ADRs: why the engine is built this way |
| [Customizing the engine](Engine.md) | Developers | Architecture, new controller, new trigger, tests |
| [Web match smoke](Web-Match-Smoke.md) | Developers | CI test that plays full matches in the browser and catches freezes |
| [File layout](File-Layout.md) | Developers | The 250-line rule, one responsibility per file, splitting a file, parallel PRs |
| [Performance](Performance.md) | Developers | Parallel loading, frame pacing, benchmarks |
| [Reverse engineering the browser port](Ikemen-Web-Reverse-Engineering.md) | Developers | How a 78-fighter M.U.G.E.N build runs in a browser, and what we took from it |
| [Replays](Netplay-and-Replays.md#saved-replays-in-the-game-replays) | Players | Saved fights, replay browser, playback speed |
| [Research: fighting games](Research-Fighting-Games.md) | Developers | Survey of other fighters and prioritized improvement list |
| [M.U.G.E.N code study](MUGEN-Code-Study.md) | Developers | Goku GT and four Mortal Kombat fighters read line by line |
| [Dissection of four fighters](MUGEN-Dissection.md) | Developers | Aizen, Gogeta, Goku SSJ and SSJ4: files, commands, normals, move patterns |
| [Remaking a M.U.G.E.N fighter](Remaking-a-MUGEN-Fighter.md) | Creators | Recipe and mapping to UMF, with the Captain Marlow Reyes rebuild |
| [MUGEN conversion checklist](MUGEN-Conversion-Checklist.md) | Creators | What the MUGEN to UMF converter migrates, what is partial and what is missing |
| [Ability library](Ability-Library.md) | Creators | Reusable blocks (`blink`, `vfx`, `quake`, `projectile.repeat`, kit `abilities`) and the MUGEN gap map |
| [CPU tactics](AI-Tactics.md) | Developers | Anti-air, whiff punish, hit confirm and meter rules of the CPU |
| [Fighter study](Fighter-Study.md) | Developers | 50+ fighters surveyed and the moves they inspired |
| [Smoke test (debug mode)](Smoke-Test.md) | Developers | One command checks every main feature on desktop and web, with screenshots and a report |
| [Web QA pipeline](Web-QA.md) | Developers | Parallel CI shards that play the wasm build in Chromium, with prints and logs on every failure |
| [Stress and resilience](Stress-and-Resilience.md) | Developers | Fuzzing, spawner caps, hot path numbers |
| [Native animation audit](Native-Animation-Audit.md) | Developers | Pose coverage of the native roster |
| [Character art guidelines](Character-Art-Guidelines.md) | Creators | Sprites, axis, animation timing, hit boxes, effects |
| [Authoring tool survey](Authoring-Tool-Survey.md) | Developers | What Fighter Factory Studio checks and how to match it |
| [Research: story mode](Research-Story-Mode.md) | Developers | Survey behind the story mode design |
| [Media capture](Media-Capture.md) | Developers | Screenshots and GIFs from the web build in headless Chromium |
| [Troubleshooting](Troubleshooting.md) | Everyone | Common errors and diagnostic tools |

## Accepted formats

| Format | Use | Files |
|---|---|---|
| UMF | Native declarative fighter | `assets/chars/<id>.json` |
| M.U.G.E.N | Classic fighters and stages | `.def`, `.sff` v1/v2, `.air`, `.cmd`, `.cns`, `.snd`, `.act` |

UMF and M.U.G.E.N fighters run on the same state machine and can fight each other.

## Roadmap

Compatibility plans and architecture decisions are in [`docs/ROADMAP.md`](../ROADMAP.md). Items marked **planned** in this wiki do not exist in the current version yet.

## Compatibility status

The progress toward Ikemen GO v1.0.0 parity is tracked in [issue #135](https://github.com/juninmd/ultimate-mugen/issues/135), with one issue per missing controller, trigger or feature. The lists of supported controllers, triggers and redirections in [CNS scripts](CNS-Scripts.md) are checked against the engine by `cargo test -p ume-engine --test it wiki_sync::`: a listed name the engine does not handle, an implemented name that is not listed, or a mismatch between the English and Portuguese pages fails the test. Every character load also reports the controllers, triggers and parameters it uses that the engine ignores (see "Load diagnostics" in the same page).

## Acknowledgments

Thanks to the [Ikemen GO](https://github.com/ikemen-engine/Ikemen-GO) team and to Elecbyte, creator of M.U.G.E.N, for the inspiration.
