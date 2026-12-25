# Scripts CNS

Toda lógica de luta, inclusive a dos lutadores UMF, roda como CNS: estados (`[Statedef]`), controllers (`[State]`) e triggers. Para programar um lutador à mão, use o formato M.U.G.E.N (pasta com `.def`, `.cns`, `.cmd`) e coloque em `mugen/chars/`.

Sintaxe moderna ZSS (do Ikemen-GO): **planejado**, compilando para o mesmo bytecode.

## Arquivo `.def`

```ini
[Info]
name = "Meu Lutador"
displayname = "Meu Lutador"
author = "você"
localcoord = 320, 240

[Files]
cmd = meu.cmd
cns = meu.cns
st = meu.st
stcommon = common1.cns
sprite = meu.sff
anim = meu.air
sound = meu.snd
pal1 = meu1.act
```

`localcoord = 1280, 720` marca personagem HD; a engine escala sozinha.

## Exemplo de estado

```ini
[Statedef 1000]
type = S
movetype = A
physics = S
anim = 1000
ctrl = 0
velset = 0, 0
poweradd = 30

[State 1000, golpe]
type = HitDef
trigger1 = AnimElem = 3
attr = S, SA
damage = 90, 10
animtype = Heavy
guardflag = MA
pausetime = 12, 12
sparkno = 2
ground.type = High
ground.hittime = 18
ground.velocity = -5
air.velocity = -4, -6
fall = 1

[State 1000, fim]
type = ChangeState
trigger1 = AnimTime = 0
value = 0
ctrl = 1
```

E no `.cmd`:

```ini
[Command]
name = "hadou"
command = ~D, DF, F, x
time = 20

[Statedef -1]

[State -1, hadou]
type = ChangeState
value = 1000
triggerall = command = "hadou"
trigger1 = statetype = S && ctrl
```

Extras de comando (Ikemen GO 1.0):

| Recurso | Comportamento |
|---|---|
| Passo `N` | Direção neutra: nenhuma direção pressionada (`command = N, x`, `~D, N, x`, `N+x`). O passo neutro é um estado mantido, como `/`, e vale enquanto nenhuma direção está pressionada |
| `pausebuffer` | `[Command]` (ou `command.pausebuffer` em `[Defaults]`) mantém ativo por esse número de ticks extras um comando disparado durante hit pause, hit shake ou pause/super pause, para que possa ser lido quando a pausa terminar. Também aceita `buffer.pausetime`. Padrão 0 |
| Estados customizados | Quando um jogador roda um estado de outro personagem (`TargetState`, `p2getp1state`), `Command` usa os comandos do dono do estado contra a entrada do jogador no estado |

## State controllers suportados

`AfterImage` `AfterImageTime` `AllPalFX` `AngleAdd` `AngleDraw` `AngleMul` `AngleSet` `AppendToClipboard` `AssertSpecial` `AttackDist` `AttackMulSet` `BGPalFX` `BindToParent` `BindToRoot` `BindToTarget` `ChangeAnim` `ChangeAnim2` `ChangeState` `ClearClipboard` `CtrlSet` `DefenceMulSet` `DestroySelf` `DisplayToClipboard` `DizzyPointsAdd` `DizzyPointsSet` `DizzySet` `EnvColor` `EnvShake` `Explod` `ExplodBindTime` `FallEnvShake` `ForceFeedback` `GameMakeAnim` `Gravity` `GuardBreakSet` `GuardPointsAdd` `GuardPointsSet` `Helper` `HitAdd` `HitBy` `HitDef` `HitFallDamage` `HitFallSet` `HitFallVel` `HitOverride` `HitVelSet` `LifeAdd` `LifeSet` `MakeDust` `MapAdd` `MapReset` `MapSet` `ModifyExplod` `ModifyProjectile` `ModifySnd` `MoveHitReset` `NotHitBy` `Null` `Offset` `PalFX` `ParentVarAdd` `ParentVarSet` `Pause` `PlayerPush` `PlaySnd` `PosAdd` `PosFreeze` `PosSet` `PowerAdd` `PowerSet` `Projectile` `RedLifeAdd` `RedLifeSet` `RemapPal` `RemoveExplod` `RemoveText` `ReversalDef` `RootVarAdd` `RootVarSet` `ScreenBound` `SelfState` `SndPan` `SprPriority` `StateTypeSet` `StopSnd` `SuperPause` `TagIn` `TagOut` `TargetBind` `TargetDrop` `TargetFacing` `TargetLifeAdd` `TargetPowerAdd` `TargetState` `TargetVelAdd` `TargetVelSet` `Text` `Trans` `Turn` `VarAdd` `VarRandom` `VarRangeSet` `VarSet` `VelAdd` `VelMul` `VelSet` `VictoryQuote` `Width`

Também suportados: `Zoom` `Camera` `Cinema` `SlowMo` `GroundLevelOffset` `Depth` `DepthBound` `ReversalDef` `HitOverride` `FallEnvShake` `RemapPal` `StopSnd` `SndPan` `VictoryQuote` `FinishDone` `ForceFeedback` `Offset` `Null` `DisplayToClipboard` `AppendToClipboard` `ClearClipboard`.
Limites dos controladores mais simples: `Offset` desloca somente o sprite desenhado, nunca as caixas de colisão nem a posição; `Null` não faz nada; `VictoryQuote` guarda o seu `value` no lutador para a apresentação da frase de vitória; `ForceFeedback` vira um evento de vibração para o personagem (`self = 1`) ou para o oponente; `StopSnd` e `SndPan` agem nos canais de som iniciados pelo personagem; `DisplayToClipboard`, `AppendToClipboard` e `ClearClipboard` guardam as últimas 10 linhas no lutador (`%d`, `%i`, `%f`, `%%`, `\n` e `\t` no texto, até 5 `params`).

Notas de tremor e som: `EnvShake` (e os parâmetros `envshake.*` / `fall.envshake.*` do HitDef) aceitam `dir`: `0` (padrão) balança o cenário nos dois eixos, `1` só na horizontal e `2` só na vertical; valores acima de 2 contam como 2. `PlaySnd` aceita `stopongethit` e `stoponchangestate`. Um som marcado é interrompido quando o personagem que o iniciou apanha (ou defende) ou entra em outro state; um novo `PlaySnd` no mesmo `channel` substitui as marcas anteriores, e `StopSnd` continua parando o canal. As marcas viajam junto com o evento de som: a engine só as informa e quem interrompe é a interface.

Notas sobre Explod: `ignorehitpause` vale 1 por padrão (use 0 para congelar junto com o hit pause do dono). `postype = left/right/front/back` e `space = screen` mantêm o explod fixo na tela enquanto a câmera se move. `ModifyExplod` aceita `vel`, `accel`, `pos`, `scale`, `bindtime`, `removetime`, `sprpriority`, `ontop`, `under`, `removeongethit`, `ignorehitpause`, `facing`, `vfacing`, `supermovetime`, `pausemovetime` e `trans`; `facing` é relativo ao dono. `ExplodBindTime` só altera o tempo de vínculo. O tamanho e os deslocamentos dos quadros seguem só o `scale` dele, nunca a escala de `[Size]` do dono. Um `Helper` é desenhado com os próprios `size.xscale` e `size.yscale`, os mesmos que as caixas de acerto dele usam.

Efeitos de paleta empilham nesta ordem: `BGPalFX` do cenário, depois `AllPalFX`, depois o `PalFX` do próprio lutador. Eles valem no tick em que mudam (sem quadro de atraso), e um trans `Sub` ignora o tom da paleta enquanto o trans aditivo o mantém. `hue` (graus) gira as cores em torno do eixo cinza e `sinhue` oscila essa rotação usando o período do `sinadd`; os dois funcionam nos três controllers de paleta.

Canais de som: `PlaySnd` aceita `loop`, `loopstart`/`loopend` (milissegundos), `loopcount` (0 = infinito), `stopongethit`, `stoponchangestate`, `pan`/`abspan`, `volumescale` e `freqmul`; `ModifySnd` reajusta `channel`, `pan`, `volumescale` e `loopstart`/`loopend` de um canal vivo. Formato de música não suportado gera aviso e cai para a trilha embutida (trackers são rejeitados por decisão, veja [decisões de compatibilidade](Decisoes-de-Compatibilidade.md)).

Parâmetros de vida do HitDef: `redlife` é subtraído do red life do defensor (a faixa entre `Life` e `RedLife` é a parte do dano que ele não cobre), `dizzypoints` e `guardpoints` drenam os medidores de tontura e guarda (zero ativa `Dizzy`/`GuardBreak` e entra no estado de tontura 5300 ou no de quebra de defesa 5400, veja [Sistemas de vida](Sistemas-de-Vida.md)), `score` alimenta o placar do atacante e do defensor, `sparkscale` escala o spark do golpe, `missonoverride` mostra o texto `MISS` quando um `HitOverride` absorve o golpe, `unhittabletime` dá N ticks de invencibilidade ao defensor (a contagem pausa durante o hit pause) e `xaccel` desloca o defensor na horizontal enquanto estiver no estado de dano. `attack.depth` é lido e ignorado (a engine é 2D). `p2clsncheck = 0` deixa o golpe conectar sem caixas do defensor e `p2clsnrequire = n` exige a caixa Clsn2 `n` do defensor (índice -1 = qualquer).

Notas de helper: um helper congela durante `Pause` e `SuperPause`, a menos que ainda tenha ticks de `pausemovetime` / `supermovetime` ou tenha nascido com `pausebool = 1`, que o faz ignorar qualquer pausa. Helpers com `keyctrl = 1` só recebem os comandos do root enquanto o round é lutado; decidido o round, não recebem nenhum. Um helper roda o próprio `-1` (só com `keyctrl = 1`), mas nunca o `-2` ou `-3` do root. Na tela de vitória (estado de round 4) os helpers ficam congelados e ocultos.

`ChangeAnim2` toca a animação do AIR do dono do estado com os sprites e a paleta do jogador que está no estado, como no M.U.G.E.N., então o oponente arremessado mantém a própria aparência (os grupos padrão de hit 5000+). Um lutador nativo sem esse sprite mostra o primeiro frame da própria animação com esse número (ou da cadeia de fallback).

## Controllers Ikemen, de cenário e de jogador

`PlayBGM` `StopBGM` `ModifyBGM` `ModifyStageVar` `ModifyStageBG` `ModifyBGCtrl` `ModifyPlayer` `PrintToConsole` `RunState` `Height` `GetHitVarSet` `ModifyHitDef` `ModifyReversalDef` `OverrideClsn` `ResizeClsn` `TransformClsn` `TargetAdd` `TargetScoreAdd` `TargetRedLifeAdd` `TargetDizzyPointsAdd` `TargetGuardPointsAdd` `ScoreAdd` `RoundTimeSet` `RoundTimeAdd` `AssertCommand` `AssertInput` `ShiftInput` `RemapSprite` `TransformSprite` `MatchRestart`

Faltam (planejado ou rejeitado por decisão, interpretados e ignorados com um aviso): `Storyboard` `RemoveStoryboard` `Dialogue` `SaveState` `LoadState` `LifebarAction` `ChangeMovelist` `LoadFile` `SaveFile` `ShaderSet`

Parâmetros e comportamento em [Ikemen extensions](../Ikemen-Extensions.md).

## Triggers suportados

`Abs` `ACos` `AILevel` `Alive` `Anim` `AnimElem` `AnimElemNo` `AnimElemTime` `AnimElemVar` `AnimExist` `AnimLength` `AnimPlayerNo` `AnimTime` `ASin` `ATan` `AuthorName` `BackEdge` `BackEdgeBodyDist` `BackEdgeDist` `BottomEdge` `CameraPos` `CameraZoom` `CanRecover` `Ceil` `Clamp` `ClsnOverlap` `ClsnVar` `Command` `Cond` `Const` `Const240p` `Const480p` `Const720p` `Cos` `Ctrl` `DisplayName` `Dizzy` `DizzyPoints` `DizzyPointsMax` `DrawGame` `E` `Exp` `ExplodVar` `facing` `Floor` `Form` `FrontEdge` `FrontEdgeBodyDist` `FrontEdgeDist` `FVar` `form` `GameHeight` `GameTime` `GameWidth` `GetHitVar` `GuardBreak` `GuardPoints` `GuardPointsMax` `HelperIndexExist` `HelperName` `HelperVar` `HitCount` `HitDefAttr` `HitFall` `HitOver` `HitPauseTime` `HitShakeOver` `ID` `IfElse` `IkemenVersion` `Index` `InGuardDist` `InputTime` `IsHelper` `IsHomeTeam` `LeftEdge` `Life` `LifeMax` `Ln` `Log` `Lose` `LoseKO` `LoseTime` `MajorVersion` `Map` `MatchNo` `MatchOver` `Max` `Min` `MoveContact` `MoveGuarded` `MoveHit` `MoveReversed` `MoveType` `MugenVersion` `Name` `NumEnemy` `NumExplod` `NumHelper` `NumPartner` `NumProj` `NumProjID` `NumTarget` `NumText` `P1Dist` `P1Name` `P2BodyDist` `P2Command` `P2Ctrl` `P2Dist` `P2Life` `P2MoveType` `P2Name` `P2Power` `P2StateNo` `P2StateType` `P3Name` `P4Name` `P5Name` `P6Name` `P7Name` `P8Name` `PalFXVar` `PalNo` `ParentDist` `Physics` `Pi` `PlayerIDExist` `pos` `Power` `PowerMax` `PrevStateNo` `ProjCancelTime` `ProjClsnOverlap` `ProjContact` `ProjContactTime` `ProjGuarded` `ProjGuardedTime` `ProjHit` `ProjHitTime` `ProjVar` `Random` `RandomRange` `RedLife` `RightEdge` `RootDist` `RoundNo` `RoundsExisted` `RoundState` `RunOrder` `ScreenPos` `SelfAnimExist` `SelfCommand` `Sign` `Sin` `SpritePlayerNo` `SpriteVar` `Sqrt` `Standby` `StateNo` `StateTime` `StateType` `SysFVar` `SysVar` `Tan` `TeamMap` `TeamMode` `TeamSide` `TicksPerSecond` `Time` `TimeMod` `TopEdge` `UniqHitCount` `Var` `vel` `Win` `WinKO` `WinPerfect` `WinTime` `AirJumpCount` `Alpha` `Angle` `BotBoundBodyDist` `BotBoundDist` `Const1080p` `HitByAttr` `HitDefVar` `HitOverridden` `HitVel` `InCustomAnim` `InCustomState` `InRunState` `IntroState` `IsAsserted` `JugglePoints` `LastPlayerID` `LayerNo` `LocalCoord` `MemberNo` `MoveCountered` `MoveHitVar` `NumPlayer` `NumStageBG` `OutroState` `ParentExist` `PlayerIndexExist` `PlayerNo` `PrevAnim` `PrevMoveType` `PrevStateType` `Scale` `ScreenHeight` `ScreenWidth` `SelfStateNoExist` `SprPriority` `StageBackEdgeDist` `StageBGVar` `StageConst` `StageFrontEdgeDist` `StageVar` `TeamLeader` `TeamSize` `TopBoundBodyDist` `TopBoundDist` `XAngle` `XShear` `YAngle` `ZoomVar` `Attack` `Defence` `AttackMul` `DefenceMul` `ReceivedDamage` `ReceivedHits` `ComboCount` `Score` `ScoreTotal` `Round` `RoundTime` `TimeRemaining` `TimeElapsed` `TimeTotal` `FightTime` `RoundsWon` `FirstAttack` `DecisiveRound` `ConsecutiveWins` `GameMode` `IsHost` `Lerp` `StageTime`

`form` retorna o índice da forma de transformação UMF nativa ativa (`0` na forma base); personagens M.U.G.E.N legados retornam `0`.

Notas de projétil: o projétil guarda o lado do time e o jogador raiz no momento em que nasce. Virar, ou o dono mudar de lado depois, não altera quem ele pode acertar. `NumProj` e `NumProjID` contam todos os projéteis do root do jogador, inclusive os disparados por helpers, e continuam contando depois que o helper é destruído. Um projétil cujo helper sumiu ainda acerta e é creditado ao root.

Faltam (planejado): `PlayerID`.

## Triggers de borda da tela

`LeftEdge` e `RightEdge` são absolutos: sempre devolvem a borda esquerda e a direita da tela. `FrontEdge` e `BackEdge` dependem de `Facing`: quem olha para a direita lê `FrontEdge = RightEdge` e `BackEdge = LeftEdge`, e quem olha para a esquerda lê o contrário. Os quatro usam as unidades do `localcoord` do personagem e as mesmas bordas de `FrontEdgeDist` e `BackEdgeDist`, então `(FrontEdge - X) * Facing` é igual a `FrontEdgeDist` (com `X` a posição do personagem no mundo).

## Distâncias entre localcoords diferentes

Todo trigger de posição e distância converte o resultado do espaço do mundo para o localcoord do personagem que o avalia (`P2Dist`, `P2BodyDist`, `RootDist`, `ParentDist`, `ScreenPos`, `LeftEdge`/`RightEdge`/`FrontEdge`/`BackEdge` e a família `...EdgeDist`). Numa luta 1280x720 contra 320x240, o mesmo vão aparece 4 vezes maior para o personagem HD. `P2BodyDist` subtrai as larguras frontais dos dois depois de convertê-las para o mundo, então vale 0 quando as caixas se tocam, seja qual for o localcoord de cada personagem. `P2Dist` e `P2BodyDist` dependem apenas das duas posições: a câmera nunca interfere, inclusive nos estados customizados de um arremesso.
## Zoom da câmera

`Zoom` muda a escala da câmera (1 = normal, acima de 1 = mais perto). A câmera é determinística: avança um passo por tick, sem relógio.

| Parâmetro | Padrão | Significado |
| --- | --- | --- |
| `scale` | 1 | Escala pedida |
| `time` | 1 | Ticks em que o pedido continua ativo; dispare a cada tick para mantê-lo |
| `delta` | 0 | Somado à escala pedida a cada tick do pedido (uma rampa) |
| `pos` | 0, 0 | Deslocamento do foco da câmera no localcoord do jogador |
| `lag` | 0 | 0 vai à escala pedida em um tick; valores próximos de 1 suavizam (`1 - lag` da distância restante por tick) |
| `zoomindelay` | 0 | Ticks de espera antes de um zoom-in (`scale > 1`) começar |
| `bound` | 1 | 1 mantém a escala dentro dos limites do cenário (`zoomin` como maior escala, `1 / zoomout` como menor, ampliada pelo zoom-out de equipes) e o deslocamento dentro dos limites do cenário; 0 só limita a escala a 0.25..4 e ignora os limites do cenário |

Quando o pedido termina, a câmera volta à escala normal usando `zoominspeed` / `zoomoutspeed` do cenário.

`CameraZoom` devolve a escala atual da câmera. `ZoomVar(<nome>)` expõe o estado do zoom: `scale` (atual), `target` (escala pedida), `active`, `time` (ticks restantes), `posx`, `posy`, `lag`, `delta`, `delay`, `bound`, `min` e `max` (limites de escala permitidos pelo cenário agora). Todos os nomes valem 0 (ou a escala atual em `target`) quando nenhum `Zoom` está ativo.

## Controladores de câmera e nível do chão

O motor é 2D, então não há eixo Z: `Pos Z`, `Vel Z` e os outros componentes Z sempre valem 0.

- `Zoom` é ignorado em lutas com muita gente (equipes com mais de um e Arena de Poder), menos quando vem do lutador que você controla ou de um ajudante dele. Ali ele só pode afastar a câmera.
- `Camera` (`pos`, `zoom`, `bound`, `lag`, `time`): move o foco da câmera por `pos` (localcoord do jogador) e, opcionalmente, define a escala da câmera com `zoom`. Usa o mesmo mecanismo do `Zoom` (veja acima): `bound = 1` mantém o deslocamento dentro dos limites do cenário e a escala dentro dos limites de zoom do cenário, `lag` suaviza o zoom, `time` é o número de ticks em que o pedido fica ativo. Sem `zoom`, a escala atual é mantida.
- `Cinema` (`bars`, `slow`, `invert`, `lines`, `flash`): ativa barras letterbox (`bars` 0..1), câmera lenta determinística (`slow` ticks), flash de impacto invertido (`invert = 1`), linhas de velocidade (`lines` 0..1) e flash colorido (`flash = r, g, b`).
- `SlowMo` (`time`): ativa câmera lenta determinística por `time` ticks.
- `GroundLevelOffset value = n`: eleva em `n` pixels o chão sob este personagem (negativo cava), que passa a ficar sobre o chão elevado com pouso, física de chão e detecção de golpe no chão/ar normais. `Pos Y` é medido a partir do chão do próprio personagem (0 enquanto está sobre ele); `ScreenPos Y` e a altura de criação de projéteis, explods e helpers incluem o deslocamento. O deslocamento zera no início do round.
- `Depth` e `DepthBound` são aceitos mas ignorados (Z está fora do escopo); o primeiro uso imprime um aviso (`depth is accepted but ignored: the engine has no Z axis`) e o personagem não é alterado.

## Triggers de tela, câmera e cenário

Todas as distâncias e tamanhos usam o localcoord do jogador que avalia. Triggers "relativos ao zoom" mudam quando a câmera dá zoom (o zoom-out de 5v5, `Zoom`, `Camera`).

| Trigger | Relativo ao zoom | Significado |
| --- | --- | --- |
| `ScreenWidth`, `ScreenHeight` | sim | Tamanho da área visível (`GameWidth` / `GameHeight` continuam devolvendo o tamanho bruto da vista em pixels do jogo) |
| `TopBoundDist` | sim | Distância da posição do jogador até o ponto mais alto que o cenário deixa a câmera mostrar (`boundhigh`, elevado por `dynamicboundhigh`) |
| `TopBoundBodyDist` | sim | O mesmo, menos o `size.height` do jogador (cabeça até o teto) |
| `BotBoundDist`, `BotBoundBodyDist` | sim | Distância dos pés até o ponto mais baixo que a câmera mostra (`boundlow` mais a altura da vista); iguais porque a origem fica nos pés |
| `StageFrontEdgeDist`, `StageBackEdgeDist` | sim | Distância até os limites laterais do cenário (`boundleft` / `boundright` ampliados por meia vista) à frente / atrás do jogador, conforme `Facing` |
| `NumStageBG` / `NumStageBG(id)` | não | Número de camadas de fundo do cenário, opcionalmente só as com o `id` dado |
| `StageBGVar(id, nome)` | não | Valor atual da primeira camada com esse `id`: `pos.x`, `pos.y` (início mais rolagem e senoide), `start.x/y`, `delta.x/y`, `velocity.x/y`, `tile.x/y`, `layerno`, `id`, `visible`, `enabled`, `sprite.group`, `sprite.index`; id ou nome desconhecido dá 0 |
| `StageConst(nome)` | não | Número do grupo `[Constants]` do cenário (0 se faltar ou nos cenários nativos) |
| `Const1080p(n)` | não | `n` convertido de um desenho com 1920 pixels de largura para o localcoord do jogador |
| `LocalCoord X` / `LocalCoord Y` | não | Largura / altura do localcoord do jogador |
| `Angle`, `Scale X/Y`, `Alpha X/Y`, `SprPriority`, `LayerNo` | não | O estado de desenho atual do jogador (`Alpha` é origem / destino, 256 / 0 quando opaco). `XAngle`, `YAngle` e `XShear` valem 0: o renderizador 2D não tem inclinação nem cisalhamento |
| `ZoomVar(nome)`, `CameraZoom` | sim | Veja "Zoom da câmera" |

## Redirecionamentos

`parent` `root` `helper` `target` `partner` `enemy` `enemynear` `playerid` `p2` `stateowner` `nearestfoe`

`helper(id)` e `target(id)` aceitam um ID opcional; `partner(n)` é o n-ésimo outro jogador não-helper do mesmo lado (padrão 0; um helper redireciona pelo seu root; NaN quando não existe); `enemy(n)` e `enemynear(n)` escolhem o n-ésimo oponente. Exemplo: `trigger1 = enemynear, life < 200`. `nearestfoe` (extensão do motor) escolhe o oponente vivo e fora de standby mais próximo em 2D (x e y), útil em lutas de equipe; cai para `enemy(0)` quando ninguém está vivo. Exemplo de busca: `x = (NearestFoe,Pos X - Pos X) * Facing`.

## Expressões

- Inteiro vs. float como no M.U.G.E.N: `7 / 2 = 3`, `7.0 / 2 = 3.5`.
- Intervalos: `stateno = [200, 299]`, `(200, 299]`.
- Operadores: `+ - * / % ** ! && || ^^ & | ^ ~ = != < <= > >=` e `:=` em `var(n) := valor`.

## Regras de pausa e congelamento

| Entidade | Hit pause (atacante) / hit shake (defensor) | `Pause` | `SuperPause` |
|---|---|---|---|
| Lutador ou helper | Animação, `Time`, física e timers param; só rodam controllers com `ignorehitpause = 1` | Congelado, exceto quem pausou durante `movetime` e helpers com ticks de `pausemovetime` restantes | Congelado, exceto quem pausou durante `movetime` e helpers com ticks de `supermovetime` restantes |
| Explod | Continua com `ignorehitpause = 1` (padrão); com `0` para enquanto o dono está em hit pause ou hit shake, inclusive o vínculo de posição | Congelado, salvo ticks de `pausemovetime` restantes | Congelado, salvo ticks de `supermovetime` restantes |
| Projétil | Não é afetado pelo hit pause do dono | Congelado, salvo ticks de `pausemovetime` restantes | Congelado, salvo ticks de `supermovetime` restantes |

- O orçamento de `pausemovetime`/`supermovetime` gasta um tick por frame congelado e só pelo seu próprio tipo de pausa.
- `AnimTime`, `AnimElemTime`, `AnimElemNo` e `Time` mantêm o valor durante todo o hit pause ou shake e voltam no primeiro tick livre.
- `HitPauseTime` é o hit pause restante do atacante; `GetHitVar(hitshaketime)` e `HitShakeOver` descrevem o shake do defensor. Os demais campos de `GetHitVar` são uma captura feita no momento do golpe e não mudam durante o shake; o relógio de recuperação (`HitOver`) também espera o fim do shake.
- Testes de regressão: `crates/engine/tests/freeze_rules.rs`.

## Depurar

- `F2` no treino mostra hitboxes.
- `cargo run --release -p ume-engine --example mugen_check -- <pasta>` lista estados e expressões com erro.

## Diagnóstico no carregamento

Cada carregamento de personagem confere os controladores, triggers e parâmetros lidos com o que a engine realmente implementa. Não há lista fixa: cada nome desconhecido é executado uma vez numa partida descartável e marcado quando o despacho não o trata, então o relatório acompanha a engine conforme controladores e triggers são adicionados.

O relatório indica, por arquivo e estado (`.cns`, `.cmd`, `.st`, `.zss`):

| Achado | Significado |
|---|---|
| controlador não suportado | o `type` não tem implementação |
| trigger desconhecido | o nome do trigger não é avaliado pela engine |
| redirecionamento / trigger de texto não suportado | um tipo de redirecionamento (`partner`, ...) ou comparação de texto (`p3name = ...`) que a engine não resolve |
| parâmetro desconhecido | nenhum caminho do controlador lê esse parâmetro |
| flag de AssertSpecial desconhecida | a flag não é reconhecida |

Cada carga imprime um resumo no stderr (`n controladores não suportados, m triggers desconhecidos, ...`), sem repetição por nome; `TRACE=1` acrescenta os nomes com os arquivos e estados que os usam. Defina `UME_QUIET_DIAGNOSTICS=1` para silenciar.

O `mugen_check` imprime o resumo de cada personagem e, com `--strict`, imprime os detalhes e termina com código diferente de zero se algum personagem tiver achados:

```bash
cargo run --release -p ume-engine --example mugen_check -- --strict mugen/chars/kfm
```

O CI roda com `--strict` sobre `crates/engine/tests/data/chars`; um recurso usado pelos personagens de teste que a engine não implementa quebra o build. No código, `ume_engine::diagnostics::audit_cns(arquivo, texto)` devolve os achados de um trecho e `CharDef::diagnostics()` os de um personagem carregado.

## Triggers de introspecção

Triggers que leem de volta o que o personagem criou ou o que ele está desenhando. O último argumento é o nome da variável escrito sem aspas, como no Ikemen GO; um eixo é uma segunda palavra (`pos x`). Uma consulta que não encontra nada (explod, projétil ou caixa inexistente) é indefinida (NaN): qualquer comparação com ela continua indefinida e conta como falsa, então teste a existência com `NumExplod`, `NumProj` ou `HelperIndexExist` quando a diferença importar. Posições e velocidades usam as coordenadas do próprio personagem; as posições seguem a convenção de `Pos` (`x` relativo à câmera, `y` relativo ao chão).

| Trigger | Variáveis |
|---|---|
| `ExplodVar(id, índice, var)` | `id` `time` `removetime` `bindtime` `bindid` `anim` `animelem` `animelemtime` `animtime` `animplayerno` `spriteplayerno` `facing` `ignorehitpause` `layerno` `pausemovetime` `supermovetime` `sprpriority` `pos x/y/z` `vel x/y/z` `accel x/y/z` `scale x/y`. Lê o `índice`-ésimo explod do chamador com esse `id` (`id` abaixo de 0 vale qualquer um) |
| `ProjVar(id, índice, var)` | `projid` `time` `projremovetime` `projhits` `projmisstime` `projpriority` `projsprpriority` `projedgebound` `projstagebound` `lowbound` `highbound` `projhitanim` `projremanim` `projcancelanim` `projremove` `anim` `animelem` `facing` `teamside` `pausemovetime` `supermovetime` `pos x/y/z` `vel x/y/z` `accel x/y/z` `velmul x/y` `remvelocity x/y/z` `scale x/y`. Lê o `índice`-ésimo projétil vivo do chamador com esse `id` |
| `PalFXVar(var)` | `time` (ticks restantes) `add.r/g/b` `mul.r/g/b` `color` `invertall`; prefixo `bg.` ou `all.` para os efeitos de fundo e global. Sem efeito ativo vale a identidade (`add` 0, `mul` 256, `color` 256) |
| `ClsnVar(tipo, índice, borda)` | `tipo` é `clsn1`, `clsn2`, `size` ou `dummy`; `borda` é `back`, `front`, `top` ou `bottom`, relativa ao personagem e à sua direção. `size` é a caixa de corpo de `size.ground.back/front` e `size.height`; `dummy` não tem caixas |
| `ClsnOverlap(tipo, playerid, tipo)` | agora aceita `size` (nos dois lados) e `dummy` (no primeiro, nunca sobrepõe) além de `clsn1` e `clsn2` |
| `ProjClsnOverlap(índice, playerid, tipo)` | a caixa de ataque do `índice`-ésimo projétil do chamador contra uma caixa daquele jogador |
| `HelperVar(var)` | num helper: `id` `helpertype` `keyctrl` `ownpal` `preserve`; indefinido fora de um helper |
| `SpriteVar(var)` | o sprite atual: `group` `image` `width` `height` `xoffset` `yoffset` |
| `AnimElemVar(var)` | o elemento atual da animação: `group` `image` `time` `hflip` `vflip` `xoffset` `yoffset` `xscale` `yscale` `angle` `alphasource` `alphadest` `numclsn1` `numclsn2` |
| `InputTime(tecla)` | ticks em que a tecla está pressionada: `U` `D` `L` `R`, relativas `F` `B`, `N` (nada pressionado) e os botões `a` `b` `c` `x` `y` `z` `s` (maiúscula importa: `B` é trás, `b` é o botão) |
| `AnimLength` `AnimPlayerNo` `SpritePlayerNo` | total de ticks da animação (-1 se nunca termina); número do jogador dono da animação e dos sprites |
| `Index` `RunOrder` `HelperIndexExist(n)` | posição do personagem entre o root e seus helpers (o root é 0); ordem de atualização na partida, começando em 1; se o root tem o `n`-ésimo helper (base 0) |
| `IkemenVersion(major)` `IkemenVersion(minor)` | versão do comportamento do Ikemen GO seguida: 1 e 0 |
| `DisplayName = "x"` `SelfCommand = "x"` | comparações de texto com o nome de exibição e com o buffer de comandos do próprio personagem |

Ainda não implementados, e apontados pelo diagnóstico de carregamento: `BGMVar`, `SoundVar` (o núcleo da engine não guarda estado de áudio), `AnimLoopCount`, `AnimPrefix`, `HelperName`, as variáveis `angle`, `friction`, `xshear`, `drawpal.*` e `shader` de `ExplodVar`, e `attr`, `guardflag`, `hitflag`, `shadow` de `ProjVar`. Um nome de variável desconhecido é apontado uma vez por carregamento como `explodvar(nome)` e vale 0.

## Overlays para lutadores migrados

`tools/mugen2umf/overlays/` guarda patches CNS aplicados sobre uma migração exata via `--extra` (`scripts.cns`, com `override: true` para patches que substituem um estado inteiro). Um item de `scripts.cns` que é só um nome `*.cns` é lido da pasta do arquivo extra, então o CNS fica no próprio arquivo. `[Statedef -1]` e `[Statedef -2]` acrescentam ao original sem substituí-lo, e as rotas `-1` novas rodam antes das originais.

`goku_ssj4_extra.json` reconstrói o Goku SSJ4 do `mugen-assets`:

| Arquivo | O que muda |
|---|---|
| `goku_ssj4_beam_kinds.cns`, `_beam_muzzle.cns`, `_beam_stream.cns` | Kamehameha x10, Instant e Super Kamehameha: o feixe cresce das mãos até `StageFrontEdgeDist`, então atravessa até a maior arena do Torneio do Poder, e acerta também quem está colado no Goku |
| `goku_ssj4_ki_blast.cns` | as rajadas de ki no chão e no ar miram na altura do `NearestFoe`, aceleram e vivem até a borda do cenário, não até a borda da tela |
| `goku_ssj4_energy_blast.cns` | a Super Energy Blast abre em leque e depois cada rajada persegue o `NearestFoe` |
| `goku_ssj4_ryuken.cns` | o dragão Ryu Ken persegue em qualquer distância e altura, vira com `Turn`, inclina com `AngleDraw` e desacelera no contato |
| `goku_ssj4_taiyoken.cns` | a luz cega o mapa todo (60 ticks longe, 100 ticks de perto) |
| `goku_ssj4_shunkan_ido.cns` | teleporta para o lado do `NearestFoe` em qualquer plataforma e nunca para fora da arena |
| `goku_ssj4_ki_teleport.cns` | teletransporte carregado: segure soco fraco e soco forte (`x+y`) e mire com o direcional; quanto mais tempo segurar, mais longe ele vai, de um passo até 900 px em meio segundo e o mapa inteiro do Torneio do Poder em 1,4 segundo. Um fantasma mostra onde ele vai aparecer. Ele some 2 ticks depois de soltar e fica livre 8 ticks depois. Não gasta barra, mas ele fica parado e vulnerável enquanto mira |
| `goku_ssj4_close_waves.cns` | Ki Liberation mais larga e Explosive Wave que continua crescendo |
| `goku_ssj4_routes.cns` | feixes e Super Energy Blast no ar, cancelamento dos golpes normais no contato e entradas de IA para inimigos distantes |
| `goku_ssj4_afterimage.cns` | rastros `AfterImage` nas habilidades |
| `goku_ssj4_size_and_power.cns` | os efeitos seguem o tamanho novo do corpo, e cada golpe é 4 vezes mais forte, vezes 1,3 por transformação |
| `goku_ssj4_genki_dama.cns`, `_genki_dama_sphere.cns`, `_genki_dama_burst.cns` | Genki Dama (`y+z`, 1000 de barra): a esfera fica pronta em 1 segundo. Continue segurando e ela segue crescendo enquanto ele gasta 12 de barra por tick, até ficar mais larga que o mapa inteiro (mais 2000 de barra, uns 4 segundos). A câmera se afasta junto. Solte para lançar: o tamanho e o dano seguem o crescimento. Ela persegue o `NearestFoe`, esmaga e explode. Ele pode apanhar enquanto junta energia |
| `goku_ssj4_dragon_fist.cns`, `_dragon_fist_finish.cns` | Golpe do Dragão (`x+z`): investida com o dragão dourado que atravessa qualquer mapa, perfura o inimigo e o lança. Custa 1000 de barra |
| `goku_ssj4_meteor_kicks.cns` | Chutes Meteoro (`y`, 300 de barra): ele salta acima do inimigo e mergulha com os pés até 5 vezes, mais uma por transformação. Cada mergulho mira de novo no `NearestFoe`, de qualquer lado e altura |
| `goku_ssj4_meteor_rush.cns` | Arrancada Meteoro (`x`, 500 de barra): avança através dos tiros, sequência de socos, gancho, teletransporte acima do inimigo e pancada para o chão |
| `goku_ssj4_ki_barrage.cns` | Rajada de Ki (segure `z`, ou para baixo e `y`): tiros que perseguem enquanto o botão estiver apertado, 40 de barra cada, 200 para começar |
| `goku_ssj4_zanzoken_counter.cns` | Contra-ataque Zanzoken (para baixo e `x`, de graça): por 28 ticks qualquer golpe ou tiro acerta só uma imagem, e ele responde por trás. Se nada vier, fica aberto por 12 ticks |
| `goku_ssj4_forms.cns` | paleta de cada transformação: Limit Breaker e Super Saiyajin 5 |

`Pos Y` é a altura em relação ao chão do próprio lutador. Para mirar num inimigo que pode estar em outra plataforma, use a diferença de `ScreenPos Y`.

`mugenCrops` acrescenta arte que o original não tem recortando os próprios sprites dele: cada item copia as colunas `x` (relativas ao eixo) ou as últimas `tail` colunas dos quadros listados do grupo `from` para o grupo novo `to`, e cria a animação `anim` com eles. O feixe do Goku usa isso para separar o feixe original de tela cheia em origem, corpo esticável e ponta. Os números novos ficam em `mugen.added`, e o relatório de paridade os deixa de fora ao comparar os dados originais.

Outras quatro chaves do arquivo extra mudam um lutador exato sem tocar nos dados originais, que continuam passando na checagem de paridade:

- `mugenConstants` troca constantes do `.cns` pelo nome usado em `Const()`, por exemplo `"size.yscale": 1.8`. Caixas de acerto, helpers e `Const()` acompanham.
- `mugenScale` define o tamanho na tela (0,25 a 4) pelo `localcoord`: sprites, caixas, velocidades, helpers, projéteis e efeitos de tela cheia escalam juntos e nenhum controlador precisa mudar. As velocidades também escalam: divida as constantes de andar, correr e pular pelo mesmo número em `mugenConstants` para manter o ritmo original. Use `size.xscale` só quando apenas o corpo deve crescer.
- `mugenAnims` acrescenta actions feitas com sprites que o lutador já tem. Recusa um número que já existe.
- `mugenPalettes` acrescenta paletas `.act` copiadas de uma existente com alguns índices recoloridos, para o `RemapPal`.

Qualquer outra chave vai direto para o lutador: `moves`, `anims` (inclusive quadros `effect` desenhados pela engine), `passives`, `awakening` e `abilities` funcionam num lutador exato como num nativo. Um golpe novo usa uma variável livre só dele, então nunca conflita com as variáveis do autor original. O nome dado ao lutador convertido é só o da tela: `Name`, `P2Name` e `AuthorName` continuam respondendo com o `[Info]` original, porque alguns autores decidem por eles. `data.attack` define a força: continua valendo depois de um `AttackMulSet` do original, como no M.U.G.E.N. `tools/native/` do `mugen-assets` monta o elenco inteiro assim, com uma ficha curta por lutador.

```json
{"from": 3050, "frames": [12, 15, 18], "to": 3061, "x": [-150, 362], "axis": -150, "anim": 1482, "ticks": 2, "blend": "A", "clsn1": [[0, -36, 512, 56]]}
```
