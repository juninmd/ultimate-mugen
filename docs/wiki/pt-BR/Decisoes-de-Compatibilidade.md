# Decisões de compatibilidade

Esta página registra o que a engine deliberadamente não implementa, para que autores de personagens e cenários tenham uma resposta clara em vez de uma falha silenciosa.

## State controllers de módulo

A camada de módulos/motif do Ikemen é triada em grupo. Nenhum destes está implementado; o verificador de compatibilidade os reporta como controllers não suportados.

| Controller | Decisão | Motivo |
|---|---|---|
| `Storyboard` | Planejado | Depende do runtime de screenpack/storyboard; anda junto com o trabalho de screenpacks |
| `Dialogue` | Planejado | Mesmo runtime do `Storyboard` |
| `MatchRestart` | Planejado | Depende das opções de regras e de um reinício determinístico |
| `LifebarAction` | Planejado | Depende do renderizador de lifebars do `fight.def` |
| `ChangeMovelist` | Planejado | Precisa de uma move list por luta; a lista de debug é somente leitura hoje |
| `LoadFile` | Rejeitado por decisão | Personagens rodam dentro de uma luta determinística; leitura de disco por script não é permitida |
| `SaveFile` | Rejeitado por decisão | Mesma regra de sandbox do `LoadFile` |
| `SaveState` | Rejeitado por decisão | A engine não tem snapshot de rollback; reproduzir o stream de inputs é o caminho suportado |
| `LoadState` | Rejeitado por decisão | Igual ao `SaveState` |
| `ShaderSet` | Rejeitado por decisão | Shaders fazem parte do renderizador, não do conteúdo do personagem |

A lista `REJECTED_CONTROLLERS` em `crates/engine/src/diagnostics.rs` é usada pelo relatório de carga: esses nomes aparecem como `(rejected by design)` no detalhe, enquanto os planejados aparecem apenas como não suportados.

## Cenários 3D

O que é suportado:
- **Lutadores 3D** (fighters UMF desenhados a partir de um GLB, por exemplo Ichigo 3D). A simulação continua 2D. Veja [Lutadores 3D](Modelo3D.md).
- **Cenário 3D** `airport3d` ("3D Airport - Sunset"), um fundo com perspectiva nativo feito a partir de um GLB próprio. Ambos precisam da feature `model3d`, ativa por padrão.
- Somente arquivos GLB distribuídos nos assets da engine. A engine não carrega um `.glb` da pasta de um cenário MUGEN.

O que não é suportado: cenários MUGEN que pedem um modelo (`[Model]`, `model = *.glb`, `[StageInfo] scene = ...`). O loader de cenário detecta o pedido, mostra um aviso por cenário (`glTF/3D models are not supported; rendering the 2D background layers instead`) e renderiza as camadas 2D do cenário. Um cenário só com modelo 3D não tem fallback. Não verificado: o que um cenário sem camadas 2D desenha. Para checar, carregue um cenário assim e veja o teste `load_stage` em `crates/formats/tests/stage_3d.rs`.

O Ikemen GO traz suporte básico a cenários glTF (`.glb`/`.gltf`). Ele é creditado como referência nesta área.

## Música de tracker

Música `xm`, `it`, `mod` e `s3m` é **rejeitada por decisão** por enquanto. O backend de áudio decodifica ogg/vorbis, mp3, flac e wav; uma faixa não suportada gera aviso e a luta continua com a música embutida em vez de ficar muda.

## Desvios de física intencionais

| Comportamento | M.U.G.E.N | Ultimate MUGEN | Motivo |
|---|---|---|---|
| `guard.dist` na resolução do bloqueio | O defensor só bloqueia enquanto o atacante ou projétil estiver dentro de `guard.dist` (padrão `size.attack.dist`, 160) | Igual: o golpe resolvido usa a posição e a escala do atacante (ou do projétil); `guard.dist = 0` mantém o comportamento sem limite | Só a entrada no estado de guarda checava a distância, então golpes e projéteis de longe eram bloqueados de qualquer ponto do cenário (`crates/engine/src/matchs.rs`). |
| Estado de hit aéreo (5000-5099) com `physics = N` | Sem gravidade: um lutador atingido por golpes repetidos com `yvel = 0` fica suspenso no ar | O lutador cai, como se o estado tivesse gravidade | Impede que lutadores flutuem enquanto um projétil continua acertando. Estados de ataque com `physics = N` (golpes de voo e pairar) e os estados próprios em que um agarrão coloca a vítima mantêm a altura programada. |
| `AnimElem = N` | Verdadeiro no primeiro quadro do elemento; o quadro em que a animação volta no laço não conta | Igual | Golpes de voo e mergulho com laço reiniciavam a velocidade a cada volta e nunca desciam. Um elemento que dura para sempre (`-1`) repetia sons e velocidades a cada quadro. |
| `ScreenBound value = 0` | O lutador pode sair da tela enquanto o controlador roda | Igual; a última escolha também vale durante a pausa de impacto | Golpes que saem voando da tela ficavam presos na borda e não terminavam. |
| `Time = 0` em estado dado por `TargetState` | Sempre roda | Igual, seja qual for o lado que agarra | Agarrões do jogador 2 pulavam o primeiro quadro do estado do jogador 1, e a pose da vítima saía errada. |
| `AnimTime` lido por um estado próprio de M.U.G.E.N. com um lutador nativo como vítima | 0 no quadro `-1` da animação da vítima | Igual: valem as regras do script, não as do dono da animação | Um lutador nativo quicado por um golpe esperava um fim de animação que nunca chegava: ficava deitado no ar, intocável, por seis segundos. |
| Vítima esquecida no ar por um agarrão (estado próprio, sem queda, quem agarrou já tem controle) | Fica lá para sempre | Cai: após 45 ticks se o estado não tem saída, 160 se a saída nunca dispara, 90 se está subindo sem gravidade, o que também conta quando quem agarrou já está em outro golpe. Nunca enquanto quem agarrou segue no mesmo ataque | Agarrões cuja continuação errava deixavam a vítima suspensa ou voando para fora da tela (`crates/engine/src/matchs/captive.rs`). |
| Estado próprio que manda a vítima para um estado que ela não tem (por exemplo 5035) | Erro, a vítima congela | O estado de golpe padrão mais próximo (queda, rasteira, deitado ou recuperação aérea) | Lutadores nativos têm menos estados de golpe que a maioria dos `common1.cns`. |
| `NotHitBy`, `HitBy` e `HitOverride` com o `time = 1` padrão | Valem no quadro que os define | Igual: `NotHitBy` e `HitBy` envelhecem no começo do próximo quadro ativo do lutador, `HitOverride` depois da checagem dos projéteis | Acabavam antes da checagem de golpes, então um filtro renovado a cada quadro não protegia nada. O dublê brilhante de um super apanhava, caía e ficava no chão como cópia do lutador. |
| `GetHitVar` no estado para onde o `HitOverride` manda o lutador atingido | Descreve o golpe que foi desviado | Igual: `damage`, `animtype`, `groundtype`, `hitcount`, os tempos e as velocidades vêm desse golpe, e nada sai da vida. `damage` responde 0 durante o tremor e o seu valor no primeiro quadro depois dele, uma vez só (deduzido de como os lutadores usam, não do manual) | `damage` era sempre 0, então uma criatura invocada que paga o próprio dano com `LifeAdd value = -GetHitVar(damage)` podia apanhar para sempre e nunca caía. Sem a leitura única, um controlador com `Time >= 0` cobraria o mesmo golpe a cada quadro. |
| Auxiliar (`Helper`) no quadro em que é criado | Roda o próprio estado antes de poder apanhar | Roda no quadro seguinte e não pode apanhar até lá | Apanhava antes que o seu `NotHitBy` ou `ChangeAnim` rodasse. |
| Auxiliar `normal` sem `keyctrl` tirado do próprio script por um golpe (uma flecha, um bumerangue) | Toca os estados de golpe comuns com o corpo do dono e pode ficar na luta para sempre | Sai da luta 20 quadros depois de deitar ou voltar ao estado 0, ou na hora se for nocauteado. Auxiliares do tipo `player` e auxiliares com `keyctrl` nunca são removidos | O lutador parecia se multiplicar ao apanhar (`crates/engine/src/matchs/lost_helpers.rs`). |
| Controle no início da luta | Todo lutador vivo recebe controle | Igual, inclusive em estados próprios de caminhada antes da luta | Lutadores com caminhada de entrada própria ficavam parados por mais de seis segundos. |
| Flash claro de tela cheia (`EnvColor`, ou um sprite branco liso de `Explod`, `Projectile` ou `Helper` cobrindo a visão) | Desenhado opaco em todo tick que o script pede | Desenhado como um clarão suave (30% de opacidade, sumindo aos poucos), no máximo um a cada 45 ticks; uma tela branca mantida pelo script pisca uma vez e devolve a cena. Desligado com movimento reduzido ou efeitos no mínimo. Flashes escuros e folhas brancas escurecidas por `PalFX` não mudam | Alguns personagens disparam uma tela branca a cada golpe de um feixe, 12 vezes por segundo, e as lutas em time somam isso. A luta ficava invisível e acima dos 3 flashes por segundo da WCAG 2.3.1. É só apresentação (`src/render/flash_guard.rs`): scripts, replays e netplay não mudam. |
| `Pause`/`SuperPause pausebg` | O cenário para, a menos que `pausebg = 0` | Igual | Os cenários continuavam se mexendo durante os supers. |
| `ModifyExplod` | Aceita os parâmetros do `Explod` | Também lê `anim`, `angle`, `shadow`, `ownpal`, `postype`, `velocity`, `supermove` e `pausemove` | Os efeitos mantinham a primeira aparência. |

