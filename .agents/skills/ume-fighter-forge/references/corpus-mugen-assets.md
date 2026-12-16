# What the mugen-assets corpus teaches

Measured on 2026-12-16 from every character of `juninmd/mugen-assets` (99 zips in `chars/`, 2,627 files, commit f3c3290) with `ume-tools mugen-census` and a one-off parser of the `.def`, `.cns`, `.st`, `.cmd` and `.air` text (HitDefs, `[Statedef -1]` routes, Clsn1 timing). To refresh or go deeper on one pack, use `mugen-census`, `mugen2umf inspect` and `mugen2umf hitdefs`. Values are `p25 / median / p75`. M.U.G.E.N units follow each pack's `localcoord` (most are 320x240), so read velocities as ratios, not as native numbers. Native defaults in `scripts/forge_kit.py` already apply these ratios to the native scale (`height` 100).

## Size of a complete M.U.G.E.N fighter

| Metric | p25 / median / p75 |
|---|---|
| Statedefs (own files, without common1) | 75 / 115 / 174 |
| AIR actions | 168 / 215 / 266 |
| Distinct sprites used by actions | 533 / 702 / 895 |
| Attack states with a HitDef, normals (200-999) | 18 / 21 / 27 |
| Specials (1000-2999) | 7 / 12 / 18 |
| Supers (3000+ or SuperPause) | 7 / 10 / 14 |
| Frames in idle / walk / run / win / intro | 6 / 7 / 6 / 7 / 9 |

A native fighter of this repo carries about 80 anims, 26 normals, 13-16 specials, 3 supers and 130-150 PNG poses. The forge default (120 poses, 18 normals, 13 specials, 3 supers) sits between the native floor (`native_quality_bar`: 17/9/3 and 3 projectiles) and the roster.

## Constants

| Constant | p25 / median / p75 |
|---|---|
| life | 1000.0 / 1000.0 / 1000.0 |
| attack, defence | median 100 and 100 (p10 attack 80) |
| airjuggle | 15.0 / 15.0 / 15.0 |
| walk fwd | 2.6 / 3.3 / 4.0 |
| walk back | -4.0 / -3.0 / -2.2 |
| run fwd | 0.0 / 6.0 / 7.5 (0 = hop-style dash) |
| back hop x | -6.8 / -5.0 / 0.0 |
| back hop y | -4.8 / -3.8 / -2.0 |
| jump y | -10.0 / -9.2 / -9.0 |
| jump x back / fwd | -4.0 / -3.5 / -3.0 and 3.2 / 3.5 / 4.0 |
| gravity (yaccel) | 0.44 / 0.44 / 0.5 |
| air jumps | 0.0 / 0.0 / 0.0 (p90 is 1) |

## HitDef numbers by attack class

`attr` second letter: N normal, S special, H hyper; third: A attack, P projectile, T throw.

| class | HitDefs | damage | pause p1 | pause p2 | ground.hittime | getpower | guardflag |
|---|---|---|---|---|---|---|---|
| normal-A | 3089 | 23 / 35 / 55 | 8 / 10 / 12 | 8 / 10 / 12 | 12 / 15 / 18 | 27 / 40 / 70 | MA, HA |
| normal-P | 232 | 10 / 30 / 32 | 0 / 0 / 10 | 5 / 8 / 10 | 15 / 15 / 15 | 0 / 0 / 0 | MA, M |
| normal-T | 228 | 0 / 0 / 15 | 0 / 0 / 0 | 0 / 0 / 4 | 15 / 15 / 20 | 0 / 0 / 50 | -, MA |
| special-A | 1356 | 20 / 40 / 68 | 1 / 8 / 12 | 4 / 8 / 12 | 15 / 17 / 20 | 0 / 25 / 50 | MA, HA |
| special-P | 657 | 10 / 20 / 50 | 0 / 0 / 3 | 5 / 6 / 10 | 15 / 15 / 20 | 0 / 0 / 25 | MA, - |
| special-T | 54 | 0 / 0 / 10 | 0 / 0 / 0 | 0 / 0 / 0 | 15 / 15 / 20 | 0 / 0 / 0 | -, MA |
| hyper-A | 798 | 19 / 30 / 47 | 1 / 4 / 8 | 3 / 8 / 11 | 15 / 20 / 30 | 0 / 0 / 0 | MA, HA |
| hyper-P | 249 | 13 / 30 / 50 | 0 / 0 / 4 | 2 / 6 / 12 | 15 / 20 / 25 | 0 / 0 / 0 | MA, - |
| hyper-T | 53 | 0 / 0 / 20 | 0 / 0 / 0 | 0 / 0 / 0 | 12 / 12 / 15 | 0 / 0 / 0 | -, MA |

Light normals pause 6-8 and stun 11-13, heavies pause 11-12 and stun 17-20. Projectiles pause the shooter 0 ticks (the shot freezes, the shooter keeps moving). Throws carry no damage in the HitDef: the damage is a `LifeAdd` in the custom state, which is why `throw.damage` in UMF is separate from `hits`.

## Frame data of attack actions

Measured on the action that the attack state plays, ticks from the first frame to the first `Clsn1`.

| band | startup | active | recovery | total |
|---|---|---|---|---|
| normals | 4 / 6 / 8 | 3 / 5 / 8 | 4 / 9 / 15 | 16 / 22 / 29 |
| specials | 0 / 5 / 10 | 5 / 10 / 20 | 0 / 1 / 15 | 14 / 26 / 40 |
| supers | 0 / 3 / 16 | 6 / 13 / 38 | 0 / 0 / 15 | 15 / 36 / 72 |

Specials and supers often show 0 startup or 0 recovery because the routed state only starts the move: in 63% of the 1,436 routed specials and supers the HitDef lives in a follow-up state or in a helper. UMF expresses the same thing with one move (frames plus `hits[].at`) or with `followUp`.

## Inputs players already know

Most common motions of routed specials and supers (buttons collapsed to P, `~` = release):

| specials | count | supers | count |
|---|---|---|---|
| `~D,DF,F,P` | 221 | `~D,DF,F,P` (with `power >= 1000`) | 174 |
| `~D,DB,B,P` | 185 | `~D,DB,B,P` (with power) | 156 |
| `~F,D,DF,P` (dragon punch) | 93 | `~D,DF,F,D,DF,F,P` | 49 |
| `P` or `P+P` alone | 85 | `~D,DB,B,D,DB,B,P` | 30 |
| `~B,DB,D,DF,F,P` (half circle) | 23 | `~D,F,D,F,P` | 14 |
| `~D,F,P`, `~D,B,P` | 22, 20 | `~F,DF,D,DB,B,P` | 9 |
| `~B,F,P` (back-forward) | 15 | | |

Many packs gate supers only by meter on a quarter circle plus two buttons. The native convention is stricter and easier to read: double quarter circles for supers and the fixed `~D, DF, F, D, DF, F, x+y` for the ultimate, so new fighters keep that.

Power gates seen in `[Statedef -1]` (`power >= N`): 100: 16, 150: 6, 180: 16, 200: 31, 500: 56, 1000: 504, 1200: 6, 1500: 113, 2000: 98, 2500: 6, 3000: 112, 5000: 8. So 1000 (one bar) is the super, 500 the EX/burst and 3000 the level-3 finisher, the same costs the native compiler shows as `1 BAR`, `500 PWR` and the ultimate's three bars.

## Features per character

How many of the 99 characters have at least one state with the feature (heuristic over controllers): air 99, helper 98, super 98, throw 86, counter 83, projectile 80, afterimage 67, multihit 57, teleport 50.

Controllers by use across the corpus (top 20): changestate 23800, playsnd 19469, explod 13641, velset 8525, hitdef 6722, changeanim 6705, varset 6524, helper 5203, assertspecial 4712, destroyself 4131, targetbind 3370, veladd 3026, nothitby 2808, statetypeset 2750, removeexplod 2520, posset 2422, null 2036, posadd 2022, modifyexplod 1875, angledraw 1665.

Every fighter has helpers (98/99): helpers carry projectiles, beams, clones and effects. Natively, `projectile`, `helpers.clones`, `helpers.stand` and `spawn` replace them; effects are `effect` frames, never fighter sprites.

## Per-character inventory

States, AIR actions, routed normal/special/super states and the notable features of each pack (helpers, supers and air states are in almost all of them and are left out).

| Character | Author | States | Actions | N/S/S | Features |
|---|---|---|---|---|---|
| Aquaman | DarkLuigi | 95 | 218 | 19/4/19 | projectile,throw |
| bane | Jmaxximus/ALEXZIQ | 129 | 266 | 23/13/7 | afterimage,counter,projectile,teleport,throw |
| Batman_Rebirth | red hood, odin123 | 86 | 222 | 20/3/10 | afterimage,counter,multihit,projectile,throw |
| blackadam | Dr.Doom and Trexrell | 94 | 205 | 21/15/3 | afterimage,counter,projectile,throw |
| BlackPanther | Arkady | 117 | 207 | 20/14/8 | afterimage,counter,multihit,projectile,throw |
| BlackWidow | Arkady, NIco & Hyper | 150 | 256 | 21/13/18 | counter,projectile,throw |
| Buckus_Asura | Dick Buckus | 215 | 266 | 27/20/25 | afterimage,counter,multihit,projectile,teleport,throw |
| Buckus_Axel | Dick Buckus | 195 | 228 | 31/12/7 | afterimage,counter,multihit,teleport,throw |
| Buckus_CapAmerica | SeanAltly & Buckus | 687 | 475 | 22/6/18 | afterimage,counter,multihit,projectile,teleport,throw |
| Buckus_Cyclops | Dick Buckus | 172 | 228 | 27/22/11 | afterimage,counter,multihit,projectile,throw |
| Buckus_Dudley | Dick Buckus | 160 | 199 | 36/12/5 | afterimage,counter,multihit,projectile,throw |
| Buckus_Eins | Dick Buckus | 154 | 178 | 28/19/4 | afterimage,counter,multihit,projectile,throw |
| Buckus_Gambit | Dick Buckus | 189 | 222 | 28/20/11 | afterimage,counter,multihit,projectile,throw |
| Buckus_Ghostkick | Dick Buckus | 181 | 205 | 30/27/8 | afterimage,multihit,throw |
| Buckus_Haggar | Dick Buckus | 236 | 225 | 32/25/11 | afterimage,counter,multihit,teleport,throw |
| Buckus_Marrow | Dick Buckus | 174 | 205 | 28/23/8 | afterimage,counter,projectile,throw |
| Buckus_Ortega | Dick Buckus | 201 | 207 | 33/11/9 | afterimage,counter,multihit,projectile,throw |
| Buckus_Scorp | Dick Buckus | 213 | 242 | 33/15/9 | afterimage,multihit,throw |
| Buckus_Sean | Dick Buckus | 193 | 211 | 28/18/11 | afterimage,counter,multihit,projectile,teleport,throw |
| Buckus_Tiger | Dick Buckus | 188 | 215 | 28/30/15 | afterimage,counter,multihit,throw |
| Buckus_Yang | Dick Buckus | 180 | 210 | 30/14/5 | afterimage,counter,multihit,teleport,throw |
| Buckus_Yun | Dick Buckus | 193 | 235 | 36/13/5 | afterimage,counter,multihit,teleport,throw |
| CaptainAmerica | Acey | 153 | 383 | 28/16/18 | afterimage,counter,multihit,projectile,throw |
| Cell_Perfect_Form | Mikel8888 | 67 | 131 | 10/6/10 | counter,projectile,teleport |
| Choujin_Android16 | CHOUJIN | 106 | 199 | 27/14/4 | afterimage,counter,multihit,projectile,throw |
| Choujin_Biohazard | CHOUJIN | 169 | 171 | 0/40/0 | counter,teleport,throw |
| Choujin_Bristol | CHOUJIN | 174 | 217 | 28/22/5 | afterimage,counter,multihit,projectile,teleport,throw |
| Choujin_Daimaoh | CHOUJIN | 143 | 225 | 25/13/4 | afterimage,counter,multihit,teleport,throw |
| Choujin_DrGero | CHOUJIN | 161 | 222 | 26/13/12 | afterimage,counter,multihit,projectile,teleport,throw |
| Choujin_MrSatan | CHOUJIN | 130 | 202 | 26/14/9 | afterimage,counter,multihit,projectile,teleport,throw |
| Cyclops | ZVitor | 105 | 215 | 19/21/14 | multihit,projectile,throw |
| Darkseid |  | 52 | 141 | 18/7/2 |  |
| Deadpool | Unlimited Team - sprit | 241 | 326 | 22/27/45 | counter,multihit,throw |
| Deidara | Mikel8888 | 79 | 222 | 27/11/6 | afterimage,counter,projectile,teleport,throw |
| Doctor_Doom | Juan Carlos | 159 | 230 | 40/1/11 | afterimage,multihit,teleport,throw |
| DoctorStrange | Arkady, Angleus & Volz | 169 | 326 | 19/12/21 | afterimage,counter,multihit,throw |
| doomsday | DC | 140 | 326 | 21/18/14 | afterimage,counter,multihit,projectile,throw |
| Freezer_4_Form | Mikel8888 | 75 | 145 | 11/14/12 | afterimage,counter,projectile,teleport,throw |
| Future_Trunks | SuperNaruto 64 | 47 | 119 | 10/6/8 | afterimage,counter,projectile |
| Ghost_Rider | Dark Rider | 115 | 175 | 20/24/12 | afterimage,counter,multihit,projectile,throw |
| Gohan_Teen_SS2 | Mikel8888 | 57 | 122 | 10/4/9 | counter,multihit,projectile,teleport |
| Gohan_Ultimate | Mikel8888 | 61 | 125 | 11/5/9 | counter,multihit,projectile,teleport,throw |
| Goku_Base | Mikel8888 | 59 | 125 | 11/6/10 | afterimage,counter,multihit,projectile,teleport,throw |
| Goku_SS | Mikel8888 | 58 | 124 | 11/5/8 | counter,projectile,teleport,throw |
| Goku_SS2 | Mikel8888 | 54 | 123 | 11/5/8 | counter,multihit,projectile,teleport |
| Goku_SS3 | Mikel8888 | 56 | 126 | 11/5/9 | counter,projectile,teleport |
| Goku_SS4 | Mikel8888 | 63 | 130 | 10/7/11 | counter,projectile,teleport |
| Goku_SSJ4_Vision | _Vision | 114 | 168 | 32/2/10 | afterimage,multihit,projectile,throw |
| GreenArrow_G | Mr.Giang | 227 | 363 | 17/19/26 | afterimage,counter,projectile,teleport,throw |
| Hashirama | Mikel8888 | 64 | 142 | 23/10/6 | counter,multihit,projectile |
| Hawkeye | Nicotinefist & Arkady | 114 | 222 | 23/8/7 | counter,multihit,projectile,throw |
| Hiruzen | Mikel8888 | 64 | 140 | 18/10/6 | afterimage,counter,projectile,teleport,throw |
| IncredibleHulk | Acey | 334 | 274 | 24/19/23 | afterimage,counter,projectile,throw |
| Ironman | ZVitor | 94 | 286 | 22/13/9 | counter,projectile,throw |
| Itachi | Mikel8888 | 106 | 247 | 18/9/7 | afterimage,counter,projectile,teleport,throw |
| Jiraiya | Mikel8888 | 128 | 245 | 21/30/26 | afterimage,counter,projectile,teleport,throw |
| JohnStewartwil | Wil.li.an and ZVitor/  | 113 | 316 | 19/21/25 | afterimage,counter,projectile,throw |
| Kid_Buu | Mikel8888 | 66 | 137 | 13/8/12 | afterimage,counter,projectile,teleport,throw |
| Krilin | Mikel8888 | 63 | 126 | 11/8/9 | afterimage,counter,multihit,projectile |
| Lobo | Buyog 2099 | 124 | 283 | 27/10/11 | afterimage,counter,projectile,throw |
| Loki | KaintheSupreme, Jarrot | 116 | 211 | 21/15/6 | afterimage,counter,multihit,projectile,teleport,throw |
| Madara_Revived | Mikel8888 | 174 | 299 | 10/23/51 | afterimage,counter,projectile,throw |
| Magneto | ZVitor | 108 | 360 | 19/8/12 | afterimage,counter,multihit,projectile,throw |
| MartianManhunter | efrencortes | 139 | 145 | 20/3/10 | afterimage,counter,multihit,projectile,throw |
| Minato | Mikel8888 | 81 | 277 | 19/9/12 | afterimage,counter,projectile,teleport,throw |
| MvC2_Cyborg | 087-B | 127 | 254 | 21/5/13 | counter,multihit,projectile,throw |
| MvC2_Iori | Hero | 196 | 273 | 29/18/14 | counter,multihit,projectile,throw |
| MvC2_Sonson | Ryou Win & Kong | 172 | 279 | 29/8/14 | counter,projectile,teleport,throw |
| MvC_DeathstrokeEO | chuchoryu | 140 | 211 | 26/4/3 | afterimage,counter,throw |
| MvC_Harley_Quinn | chuchoryu | 65 | 185 | 18/4/2 | counter,multihit,projectile |
| Naruto_Sennin | Mikel8888 | 72 | 203 | 16/0/25 | projectile,teleport,throw |
| Naruto_Start | Mikel8888 | 105 | 232 | 24/24/10 | afterimage,counter,projectile,teleport,throw |
| Nightwing_MvC | Mû & McCready | 83 | 138 | 20/18/13 | afterimage,counter,multihit,projectile,teleport,throw |
| Obito | Mikel8888 | 56 | 123 | 16/9/6 | afterimage,counter,projectile,teleport,throw |
| Orochimaru | Mikel8888 | 59 | 130 | 19/8/6 | projectile,teleport,throw |
| Pain | Mikel8888 | 110 | 247 | 39/14/8 | counter,projectile,teleport,throw |
| Piccolo | Mikel8888 | 59 | 131 | 10/6/9 | counter,projectile,teleport |
| Rikard_Kyashan | Kain the supreme,Zanna | 79 | 137 | 14/11/3 | afterimage,multihit,throw |
| Rikard_Megumi | Rikard | 102 | 198 | 22/16/9 | afterimage,multihit,teleport,throw |
| Rikard_Mika | Rikard | 95 | 192 | 23/12/6 | afterimage,counter,multihit,throw |
| Rikard_Sachiel | Rikard | 89 | 206 | 22/8/5 | counter,projectile,throw |
| Sasuke_Akatsuki | Mikel8888 | 75 | 233 | 16/13/6 | afterimage,counter,projectile,throw |
| Shazam_G | Mr.Giang | 176 | 267 | 18/12/14 | afterimage,counter,projectile,throw |
| Silver_surfer | T.O.P.S and AX | 348 | 534 | 41/76/55 | afterimage,counter,multihit,projectile,teleport,throw |
| Spiderman | ZVitor | 398 | 573 | 26/44/26 | afterimage,counter,multihit,projectile,throw |
| Storm | Alucard & WhiteMagic20 | 237 | 342 | 21/34/33 | afterimage,counter,multihit,projectile,teleport,throw |
| Supergirl | Toni | 126 | 196 | 24/18/17 | afterimage,multihit,projectile,teleport,throw |
| superman | Logansam | 90 | 193 | 22/13/12 | afterimage,counter,multihit,projectile,throw |
| Thanos | The_None | 209 | 289 | 29/10/27 | counter,multihit,projectile,teleport,throw |
| The_Joker | Sic-1 | 59 | 163 | 18/2/14 | projectile |
| TheFlashnew52 | Sic-1 | 86 | 196 | 18/5/10 | afterimage,multihit,teleport,throw |
| Thor_Odinson | Loganir & BlackDragon | 189 | 287 | 21/16/22 | afterimage,counter,multihit,projectile,teleport,throw |
| Tobirama | Mikel8888 | 48 | 130 | 17/7/6 | afterimage,counter,projectile,teleport |
| Trunks_Future_SS | Mikel8888 | 59 | 137 | 11/5/9 | counter,projectile,teleport,throw |
| Tsunade | Mikel8888 | 47 | 219 | 18/6/4 | projectile,teleport,throw |
| Vegeta_Majin | Mikel8888 | 71 | 132 | 11/6/8 | counter,projectile,teleport,throw |
| Venom | Big Eli King & DarkWol | 142 | 276 | 22/15/7 | counter,multihit,projectile,throw |
| Wolverine | ZVitor | 101 | 278 | 23/7/11 | throw |
| Wonder_Woman_New52 | Loganir | 225 | 473 | 24/16/46 | afterimage,counter,multihit,projectile,throw |

The 3 UMF packs in `umf/` (Black Widow, Goku SSJ4, Goku SSJ4 _Vision) are exact `mugen2umf` conversions: `art.type: "mugen"` plus a `mugen` block, with native `moves` and inline `scripts.cns` layered on top (`tools/*_extra.json`). They are the reference for extending an existing M.U.G.E.N fighter; this skill is for fighters made from scratch. The 51 stage zips are out of scope here (see `ume-stage-creator`).
