# Criar personagem UMF

UMF (*Ultimate Mugen Format*) descreve um lutador inteiro em **um arquivo JSON**. O compilador (`crates/native/src/compile.rs`) gera comandos, estados, HitDefs, projéteis, super pause, cancelamentos e hitboxes. O resultado roda na mesma máquina de estados dos personagens M.U.G.E.N.

## Como um golpe é definido

Este é um trecho do golpe `jab` da [definição do Kaito](../../../assets/chars/kaito.json). Ele fica na lista `moves`, e `anim` aponta para uma entrada em `anims`.

```json
{
  "id": "jab",
  "name": "Snap Jab",
  "input": "x",
  "kind": "normal",
  "anim": "jab",
  "hits": [{ "at": 2, "damage": 28, "level": "light", "hitstun": 13 }],
  "cancels": ["strong", "gale", "rise", "tide", "launcher", "overhead", "slide", "string_a"]
}
```

`at: 2` seleciona o segundo quadro da animação. O valor de `ticks` define a duração de cada quadro, a 60 ticks de simulação por segundo. O compilador gera o comando, o estado de combate e o `HitDef` com o dano e a reação ao acerto. `cancels` lista os IDs dos golpes que podem começar antes do fim da animação atual.

## Passo a passo

1. Copie um lutador pronto como base: `cp assets/chars/kaito.json assets/chars/meu.json`.
2. Troque `id` (único, minúsculo, sem espaço), `name`, `series`, `author` e `color`.
3. Opcional: coloque o `id` em `assets/chars/index.json` para definir a ordem na seleção. Os ausentes entram em ordem alfabética depois.
4. Rode `cargo run --release`. O `build.rs` embute todos os `.json` da pasta no executável.
5. Teste no **Treino** com `F2` ligado para ver hitboxes e hurtboxes.

Lutadores UMF também carregam de uma pasta, sem recompilar: coloque o `.json` em `umf/` ao lado do jogo (ou em `mugen/umf/`, ou na pasta indicada por `UME_UMF_DIR`). Arquivos de kit na mesma pasta são registrados antes, seja qual for o nome.

## Esqueleto do arquivo

```json
{
  "format": "umf/2",
  "id": "meu",
  "name": "Meu Lutador",
  "series": "Minha Série",
  "author": "você",
  "description": "Texto da tela de seleção",
  "color": "#e85d2a",
  "winQuote": "Frase de vitória",
  "intro": "Fala no início do round 1",
  "taunt": "Resposta/provocação",
  "form": "Nome da forma despertada",
  "boss": false,
  "speed": 1.0,
  "stats": {},
  "art": { "type": "sprites", "style": {}, "poses": {} },
  "palettes": [],
  "awakeningPalette": { "hair": "#f6c83e" },
  "anims": {},
  "moves": []
}
```

| Campo | Obrigatório | Descrição |
|---|---|---|
| `format` | sim | `umf/2` (`umf/1` ainda carrega) |
| `id`, `name`, `series`, `author`, `color` | sim | Identidade; `color` é a cor do cartão na seleção |
| `boss` | não | `true` esconde da seleção e coloca como chefe final do Arcade |
| `profile` | não | Nacionalidade e biografia, ver [Perfil](#perfil-nacionalidade-e-biografia) |
| `speed` | não | Multiplicador de velocidade das animações (>1 = golpes mais rápidos) |
| `stats` | não | Atributos, tabela abaixo |
| `art` | sim | Arte: `style.colors` guia a recoloração das paletas nos sprites PNG e `poses` nomeia as chaves de pose |
| `palettes` | não | Cores alternativas; cada item sobrescreve chaves de `art.style.colors` |
| `awakeningPalette` | não | Cores aplicadas sobre a paleta selecionada durante o despertar; sprites de efeitos não mudam |
| `awakeningSound` | não | `[grupo, índice]` de um som do próprio lutador, tocado quando ele se transforma; não é herdado por `extends` |
| `awakening` | não | Elemento, símbolo e cores da transformação, veja [Transformações](Transformacoes.md) |
| `anims` | sim | Animações por nome |
| `moves` | sim | Golpes |

## Reuso: `extends`, `use` e kits

Um lutador não precisa ser escrito do zero. Três recursos eliminam o copiar e colar que os pacotes M.U.G.E.N exigem (os números estão em [Estudo de código M.U.G.E.N](../MUGEN-Code-Study.md)):

| Recurso | Onde | O que faz |
|---|---|---|
| `"extends": "kaito"` | raiz | Herda tudo de um lutador ou kit já carregado: atributos, arte, animações e golpes. Uma lista (`["kaito", "storm-kit"]`) empilha vários, da esquerda para a direita. |
| `"use": "gale"` | dentro de um golpe | Clona outro golpe (de um pai ou de um golpe anterior do mesmo arquivo) com um novo `id`, mudando só os campos escritos. |
| arquivo de kit | `"format": "umf-kit/1"` | Definição parcial (golpes, animações, poses, atributos) com um `id`, compartilhada por vários lutadores. O kit `core` já vem embutido com `launcher` e `escape_burst`. |

Regras da mescla, aplicadas por `crates/native/src/kit.rs` antes do parser UMF normal:

- Objetos (`stats`, `art`, `abilities`, `passives`) mesclam chave a chave: `"stats": { "life": 1080 }` muda um número só. Uma animação em `anims` substitui a herdada por inteiro. O valor `null` remove a chave herdada.
- `stats.superDamage` (opcional) é o dano do super mais forte quando ele está num script, onde os menus não conseguem somar. Só alimenta a nota POD da [seleção de personagens](Character-Select.md); a luta não lê esse campo.
- `moves` casam por `id`. Uma entrada com parte dos campos mantém o resto (`{ "id": "gale", "name": "Crimson Gale" }`), um texto simples (`"launcher"`) lista um golpe herdado sem mudanças e `{ "id": "slide", "remove": true }` remove um. Os golpes listados vêm primeiro, na sua ordem; os herdados não citados vêm depois.
- Identidade é pessoal: `name`, `author`, `description`, `profile`, `boss` e `npc` nunca são herdados de um lutador.
- `spriteSet` reaproveita o pacote de pixel art do pai. Recolora com `palettes` e deixe `art.style.colors` herdado: são as cores de referência do pacote.
- Erros apontam o culpado (`unknown kit or fighter`, `move x uses y, which no kit or earlier move defines`) e cadeias de `extends` com mais de 8 níveis são recusadas.

Um lutador completo em 20 linhas está em [`docs/examples/umf/mika.json`](../../examples/umf/mika.json): ele herda uma definição de 39 KB e o kit [`storm-kit.json`](../../examples/umf/storm-kit.json). Teste com `UME_UMF_DIR=docs/examples/umf cargo run --release`.

## Perfil (nacionalidade e biografia)

Todo lutador tem uma nacionalidade e uma biografia curta, escritas em inglês (`en`), português do Brasil (`pt`) e espanhol (`es`). Um idioma ausente cai para `en`.

```json
"profile": {
  "country": "jp",
  "nationality": { "en": "Japanese", "pt": "Japonês", "es": "Japonés" },
  "bio": { "en": "Two short sentences.", "pt": "Duas frases curtas.", "es": "Dos frases cortas." }
}
```

- Todo lutador leva o próprio `profile`; a engine não tem tabela de perfis.
- `country` escolhe a bandeira desenhada ao lado da nacionalidade: `jp`, `br`, `no`, `us`, `cn`, `es`, `mn`, `de`, `kr`, `ar`, `au`, `ru`, `fr`, além das fictícias `underworld` e `eclipse`. As bandeiras são formas vetoriais em `src/flag/designs.rs` (sem arquivos de imagem); adicione uma entrada lá para outro país. Um código desconhecido apenas não mostra bandeira. `UME_SHOTS_ONLY=flags` salva uma folha com todas as bandeiras.
- A bandeira aparece no quadro do elenco, no cartão do lutador, na faixa de perfil abaixo do elenco e no cartão de fase do modo História.
- Mantenha cada biografia abaixo de 260 caracteres: ela precisa caber em duas linhas da tela de seleção.
- `tags` é uma lista opcional de tags de estilo de luta (`"tags": ["rushdown", "zoner"]`). A tela de seleção mostra até três como chips abaixo do elenco. As chaves conhecidas são traduzidas (`rushdown`, `grappler`, `zoner`, `balanced`, `aerial`, `trapper`, `counter`, `power`); qualquer outra aparece em maiúsculas (`storm-caller` vira STORM CALLER). A lista fica em `src/data/profile_tags.rs`.
- A tela de seleção mostra a nacionalidade e a biografia do lutador em destaque abaixo do elenco (capangas e o chefe aparecem com o filtro Chefes). O cartão de fase do modo História mostra o perfil do chefe da fase.
- Lutadores sem perfil (conteúdo M.U.G.E.N) continuam mostrando `description`.
- `cargo test --release -p ultimate-mugen profile` confere que todo arquivo de lutador em `assets/chars` tem perfil completo nos três idiomas.

## `stats`

| Campo | Padrão de exemplo | Significado |
|---|---|---|
| `life` | `1000` | Vida |
| `power` | `3000` | Barra máxima de super (1000 por nível) |
| `attack` / `defense` | `100` | Multiplicadores em % |
| `walk` | `[2.4, 2.2]` | Velocidade andando para frente / para trás |
| `run` | `[5.2, 4.6]` | Corrida para frente / recuo |
| `jump` | `[-8.4, -2.5, 0, 2.6]` | Velocidade vertical, horizontal para trás, neutra e para frente |
| `gravity` | — | Aceleração vertical |
| `airJumps` | — | Pulos extras no ar |
| `airDashes` | 1 | Air dashes por pulo (`movement.airdash.num`) |
| `height` | `100` | Altura do corpo |
| `width` | `[16, 15]` | Largura frente / trás para empurrão |

## `anims`

Cada animação é uma lista de quadros:

```json
"jab": { "frames": [
  { "pose": "jab0", "ticks": 3 },
  { "pose": "jab1", "ticks": 3, "hit": { "part": "handR", "radius": 10 } },
  { "pose": "jab0", "ticks": 5 }
], "loop": 0 }
```

Um quadro só com pose e duração pode ser escrito `"pose*ticks"`, e as duas formas se misturam na mesma lista:

```json
"jab": { "frames": ["jab0*3", { "pose": "jab1", "ticks": 3, "hit": { "part": "handR", "radius": 10 } }, "jab0*5"], "loop": 0 }
```

Rode `node scripts/umf2-migrate.mjs` antes de commitar um lutador do jogo: ele grava o layout canônico que o CI confere. Veja o [ADR 0007](../adr/0007-umf2-definitive-fighter-format.md). O formato também é um JSON Schema conferido no CI: [Esquema UMF](Esquema-UMF.md).

| Campo do quadro | Descrição |
|---|---|
| `pose` | Nome de uma pose em `art.poses` ou a pose inline (objeto) |
| `ticks` | Duração em ticks (60 por segundo); `-1` = infinito |
| `hit` | Hitbox ativa: `part` (membro ou arma) + `radius`, ou `box` `[x1, y1, x2, y2]` |
| `hurt` | `"none"` remove a hurtbox (invencível no quadro) |
| `effect` | Desenha um efeito em vez do corpo (projéteis, faíscas), ver [Quadros de efeito](Efeitos.md) |
| `offset` | Deslocamento `[x, y]` do desenho |
| `loop` | Índice do quadro onde o loop recomeça |

#### Como um frame de ataque vira hitbox

Frames desenhados com sprites em pixel usam como caixa de golpe o `box` explícito quando existir, senão uma caixa padrão semeada pelo `part` do `hit` (baixa para pés e joelhos, alta para a cabeça, média nos demais) e pelo `radius`, ajustada à silhueta do sprite; quando existe, então cada golpe mantém o próprio alcance. O compilador então remodela a caixa para as proporções medidas em 605 personagens M.U.G.E.N (`native/pixel_hit.rs`, `H` = altura em pé, 96 unidades para `height` 100):

- como um `Clsn1` do M.U.G.E.N, a caixa vai do corpo até a ponta: começa no máximo `0.10 H` à frente da origem e alcança pelo menos `0.60 H` (a mediana do M.U.G.E.N é `0.72 H` nos socos e `0.80 H` nos chutes);
- pelo menos `0.36 H` de altura, nunca acima de `0.95 H` nem abaixo do chão (socos do M.U.G.E.N ficam entre `-0.75 H` e `-0.33 H`, chutes descem até `-0.05 H`);
- a hurtbox em pé tem `0.46 H` de largura (mediana do M.U.G.E.N `0.46 H`) e a agachada `0.67 H` de altura (mediana `0.67 H`);
- um `box` explícito é usado como escrito, então mantenha-o dentro dessas proporções; a auditoria falha caso contrário.

`cargo test --release -p ume-engine --test it native_hitbox_audit::` verifica todos os frames de golpe do elenco (altura, alcance, início, largura, acima da cabeça, abaixo do chão) e `native_normal_reach` imprime e compara alcance e dano dos quatro golpes normais em pé de cada lutador.

### Nomes padrão

Animações com estes nomes viram as ações reservadas do M.U.G.E.N, então os estados comuns funcionam sem código.

| Nome | Ação | Nome | Ação |
|---|---|---|---|
| `idle` | 0 | `guardHit` | 150 |
| `turn` | 5 | `crouchGuardHit` | 152 |
| `crouchTurn` | 6 | `airGuardHit` | 154 |
| `crouchStart` / `crouch` / `crouchEnd` | 10 / 11 / 12 | `lose` / `draw` / `win` | 170 / 175 / 181 |
| `walk` / `walkBack` | 20 / 21 | `intro` | 190 |
| `jumpStart` / `jumpUp` / `jumpFwd` / `jumpBack` / `jumpDown` | 40–44 | `taunt` / `powerUp` | 195 / 196 |
| `land` | 47 | `defeat1`…`defeat4` | 197–200 |
| `run` / `hop` | 100 / 105 | `hitLight` / `hitMedium` / `hitHeavy` | 5000–5002 |
| `guardStart` / `crouchGuardStart` / `airGuardStart` | 120–122 | `hitLowLight` / `hitLowMedium` / `hitLowHeavy` | 5010–5012 |
| `guard` / `crouchGuard` / `airGuard` | 130–132 | `hitCrouch` / `hitAir` | 5020 / 5030 |
| `guardEnd` / `crouchGuardEnd` / `airGuardEnd` | 140–142 | `airRecover` / `fall` / `trip` | 5040 / 5050 / 5070 |
| `dizzy` | 5300 | `bounce` / `bounceAir` / `lieDown` / `getUp` / `dead` | 5100 / 5101 / 5110 / 5120 / 5150 |

`taunt`, `powerUp` e `defeat*` têm versão padrão se você não definir. Outros nomes recebem números livres na ordem do arquivo.

## `moves`

```json
{ "id": "gale", "name": "Onda de Vento", "input": "~D, DF, F, x", "simple": "sp1",
  "kind": "special", "anim": "gale", "invuln": [1, 3],
  "moves": [{ "at": 2, "vel": [2, -9] }],
  "hits": [{ "at": 2, "damage": 90, "level": "heavy", "launch": true }],
  "projectile": { "at": 3, "anim": "galeOrb", "hitAnim": "galeHit", "speed": [5, 0], "offset": [40, -60], "damage": 70 } }
```

| Campo | Valores | Efeito |
|---|---|---|
| `id`, `name` | texto | Identificador e nome na lista de golpes |
| `input` | sintaxe de comando, abaixo | Comando |
| `simple` | `sp1` `sp2` `sp3` `super` | Atalho de um botão (teclas 1/2/3, toque) |
| `kind` | `normal` `special` `super` | Prioridade e cancelamento: normal → especial → super em acerto ou defesa |
| `when` | `stand` (padrão) `crouch` `air` | Estado de onde o golpe sai. Um comando que termina para baixo (`~B, D, DB, z`) também sai agachado, então a direção pode continuar pressionada |
| `anim` | nome em `anims` | Animação do golpe |
| `hits` | lista | Um HitDef por item |
| `moves` | `[{ "at": quadro, "vel": [x, y] }]` | `VelSet` no quadro; use `null` para manter um eixo |
| `projectile` | objeto ou lista | Projéteis |
| `cost` | número | Barra consumida; `super` usa 1000 por padrão |
| `invuln` | `[início, fim]` | Quadros invencíveis |
| `teleport` | quadro, objeto ou lista de `{ "at", "mode", "offset", "turn" }` | Teleporte simples ou multi-etapa (`behind`, `front`, `above` ou `offset` `[x, y]`); sai naturalmente para queda aérea (`50`) se terminar com `Pos Y < 0` |
| `fx` | `aura` | Efeito visual extra |
| `explods` | `[{ "at", "anim", "pos", "postype", "bind", "removeTime", "priority", "scale", "superMove" }]` | Dispara efeitos visuais (esferas de ki, auras, overlays de super) |
| `afterimage` | `{ "at", "time", "length", "framegap", "trans", "palBright", "palContrast", "palAdd", "palMul" }` | Customiza o rastro de AfterImage |
| `shake` | `{ "at", "time", "ampl", "freq" }` (objeto ou lista) | Tremor de tela por golpe (`EnvShake`) |
| `flash` | `{ "at", "time", "color", "under", "superMove" }` (objeto ou lista) | Flash ou escurecimento de fundo (`EnvColor`) |
| `superPause` | `{ "at", "time", "pos", "anim", "darken" }` | Customiza a pausa de super |
| `velMul` / `velAdd` | `[{ "from", "to", "x", "y" }]` | Multiplica ou soma a velocidade a cada tick entre os elementos `from` e `to` da animação (`to` 0 = até o fim). `velAdd` em y é a gravidade própria do golpe, então a gravidade nativa fica desligada nesse trecho (`VelMul`, `VelAdd`) |
| `posFreeze` | `[{ "from", "to" }]` | Prende o lutador entre esses elementos (`PosFreeze`) |
| `posSet` | `[{ "at", "x", "y" }]` | Define a posição absoluta num elemento (`PosSet`) |
| `palFx` | `[{ "at", "time", "add", "mul", "sinAdd", "color", "invertAll" }]` | Flash de cor no lutador (`PalFX`) |
| `followUp` | `{ "to": "move_id", "on": "hit" \| "contact" \| "hitNow" \| "end" \| "command" \| "release", "command", "at" }` | Transição para golpe de continuação: no acerto, no fim, enquanto `command` está segurado (`command`) ou quando é solto (`release`) |
| `holdRelease` | `{ "button": "y", "tiers": [{ "at": 0, "to": "move_id" }, { "at": 45, "to": "move_id" }] }` | Segurar para carregar: o golpe fica na anim (em loop) enquanto `button` está segurado e, ao soltar ou no fim da anim, vai para o nível com o maior `at` (ticks segurados) alcançado. Os `vfx` da carga somem ao soltar |
| `spawn` | `[{ "at", "state", "id", "name", "pos", "postype", "facing", "ownPal", "superMoveTime", "pauseMoveTime" }]` | Cria um helper que roda um estado de `scripts.cns` (`Helper`) no elemento `at` da animação |
| `voice` | `1000, 0` | Grupo e índice do som do personagem tocado no início do golpe, quando o áudio estiver incluído |
| `airPhysics` | `true` | Mantém a física aérea |
| `cancels` | lista de ids | Este golpe pode ser cancelado **para** esses golpes em contato (acerto, defesa ou projétil que encosta). Declarar substitui o gatling automático a partir deste golpe |
| `throw` | `{ "damage", "bind", "launch", "at" }` | Agarrão: veja [Traços de combate](#traços-de-combate) |
| `armor` | `{ "hits", "threshold" }` | Absorve golpes enquanto o movimento está ativo |
| `parry` | `{ "window": [de, até], "spark" }` | Devolve ataques na janela de elementos da animação |
| `timestop` | ticks | Congela todos os outros |
| `burst` | `true` | Quebra de combo usável ao apanhar, inclusive em hit-stun aéreo e agachado (gasta `cost`) |
| `requires` | `{ "life": {"max": 0.5}, "enemyLife": {"min": 0.1, "max": 0.5} }` | Condição de vida: o golpe só inicia enquanto a vida do lutador (`life`) e/ou do rival (`enemyLife`) estiver entre `min` e `max`, como fração da vida máxima (0 a 1). Qualquer limite pode ser omitido. Compila para triggers `life <= lifemax * max` e `enemy,life <= enemy,lifemax * max` |
| `flight` | `true` | Pairar em 8 direções enquanto o golpe dura |

**Kits embutidos (`extends`).** Lutadores podem herdar blocos prontos via `"extends": ["core", "ki_fighter", "clone_arts", "aerial_rush"]` (`crates/native/src/kits/`): `core` entrega `launcher` e `escape_burst`; `ki_fighter` entrega `abilities.fly`, `abilities.teleport`, `abilities.superSpeed`, `abilities.charge` (com `auraColor`, `shake`, `sound`, `explod`) e o modelo de feixe multi-hit `ki_beam` (`missTime`, `hitflag`); `clone_arts` acopla clones autônomos (`helpers.clones`); `aerial_rush` adiciona voo, super velocidade e pulo aéreo duplo.

**Finisher.** Um golpe com `"kind": "finisher"` (use `throw` ou `hits` para o efeito) só fica disponível após um nocaute (`RoundState = 3` e `WinKO`). Quando o round final termina em nocaute e o vencedor tem um finisher, o round espera até 6 segundos em "FINISH HIM" para o vencedor executá-lo; executar (ou o tempo acabar) encerra a espera. Elencos sem finisher não mudam.

**Ultimate.** Um golpe cujo `id` começa com `ult_` é a ultimate do lutador, e todo lutador nativo declara uma (o comando é `~D, DF, F, D, DF, F, x+y`). O compilador gasta o medidor inteiro nela: `cost` passa a valer `3000` por padrão (as três barras do HUD), o golpe recebe 70 % de bônus de dano onde um `super` comum recebe 30 %, e o congelamento de super dura 75 ticks em vez de 55. `cargo test --release -p ume-engine --test it native_ultimates::` falha quando um lutador não tem ultimate, quando o custo não é de três barras, quando a ultimate não inicia pelo comando ou não drena o medidor, ou quando o dano medido fica abaixo de 380 ou não supera todos os supers do lutador.

### Traços de combate

- **Gatling automático.** Um golpe sem `cancels` segue o gênero: um normal cancela em qualquer normal *mais forte* (`light` < `medium` < `heavy` pelo maior nível de acerto, empate pela ordem de declaração, então sequências nunca entram em loop), normais em pé ligam nos agachados, normais aéreos encadeiam com aéreos, e todo normal cancela em todo especial e super no contato. Especiais só cancelam em outros especiais por `cancels` explícito; supers cancelam a partir de qualquer golpe.
- **Rotas explícitas.** `"cancels": ["strong", "rush"]` no `jab` faz `strong` e `rush` aceitarem o `jab` no contato. Um especial de projétil pode ser cancelado quando o projétil toca o oponente. Um especial `air` pode começar de um lançador no chão que o liste (uppercut, depois mergulho).
- **`throw`** (`damage`, `bind` `[x, y]` à frente de quem agarra, `launch` `[vx, vy]`, `at` = frame do agarrão, padrão 1). O HitDef do agarrão dispara no elemento `at` (dê uma caixa `hit` a esse frame), a vítima fica presa em `at + 1`, leva o dano em `at + 2` e é lançada, então a animação precisa de pelo menos `at + 2` frames. Agarrões ignoram defesa e falham fora do alcance.
- **`armor`** (`hits` absorvidos, `threshold` opcional = dano acima do qual a armadura quebra). Do início até o último frame de acerto o golpe recebe 35 % de dano reduzido e não é interrompido; gastos os `hits`, o próximo golpe derruba normalmente.
- **Cola de multi-hit.** Golpes com três ou mais `hits` empurram o alvo só um pouco a cada acerto exceto o último (a sequência inteira conecta) e projéteis perfurantes (4+ acertos) não empurram o alvo para fora do feixe. Defina `knockback` para desativar.

Valide com `cargo test --release --test it native_roster_lab:: -- --nocapture` (todo estado de ataque precisa conectar; imprime dano e alcance), `--test it native_combo_routes::` (todo cancel declarado encadeia de ponta a ponta) e `python scripts/audit_native_moves.py`.

### `hits[]`

| Campo | Padrão | Descrição |
|---|---|---|
| `at` | — | Quadro (1 = primeiro) em que o HitDef é ativado |
| `damage` | — | Dano |
| `guardDamage` | `damage / 8` | Dano na defesa |
| `level` | `medium` | `light` (hitstop 9, hitstun 12), `medium` (11, 16), `heavy` (13, 20) |
| `guard` | `mid` | `high`, `low`, `mid` ou `unblockable` |
| `knockback` / `airKnockback` | pelo nível | Velocidade `[x, y]` aplicada ao oponente |
| `launch` | `false` | Derruba |
| `hitstop`, `hitstun`, `spark`, `shake` | pelo nível | Ajuste fino |

### `projectile`

| Campo | Descrição |
|---|---|
| `at` | Quadro em que sai |
| `anim` / `hitAnim` | Animação em voo / ao acertar |
| `speed` / `accel` | Velocidade e aceleração `[x, y]` |
| `offset` | Posição de saída `[x, y]` relativa ao lutador |
| `damage`, `level`, `launch`, `knockback` | Como em `hits` |
| `hits` | Número de acertos |
| `removeTime` | Ticks até sumir |
| `priority` | Prioridade contra outros projéteis |

### Elementos e atordoamento

`hits[]` e `projectile` aceitam `element` (`fire`, `ice`, `lightning`, `earth`, `wind`, `water`) e `stun` (ticks extras de hit-stun). O compilador soma o hit-stun e o tremor do elemento e tinge a vítima por um instante (`PalFX`): `ice` congela por mais tempo (+16), `lightning` eletrocuta (+22 e tremor de 8 ticks), `fire` queima em vermelho, `earth` treme a tela, `wind` e `water` aplicam um tom curto. `stun` soma por cima e adiciona tremor de 5 ticks quando não há outro. Elementos desconhecidos são ignorados.

`hits[]` e `projectile` também aceitam `ownSound: true`: o `hitSound` toca do banco de sons do próprio lutador (prefixo `S` no M.U.G.E.N) em vez do banco comum de luta. O banco é todo `snd_<grupo>_<índice>.wav` ou `.ogg` (Vorbis) da pasta de sprites que o `meta.json` lista em `sounds`. Os lutadores originais guardam os sons de habilidade no grupo `210`: carga, disparo, disparo EX, impacto do projétil, dois cortes no ar, acerto, subida, avanço, burst, carga do super, soltura do super, golpe final, ultimate e chute, nessa ordem.

### Sintaxe de comando

| Símbolo | Significado | Exemplo |
|---|---|---|
| `F B U D` / `DF DB UF UB` | Direções (relativas ao lado) | `D, DF, F, x` |
| `x y z a b c` | Botões (`s` = start) | `x` |
| `,` | Em sequência | `F, F` |
| `+` | Ao mesmo tempo | `x+y` |
| `~` | Soltar | `~D, DF, F, x` |
| `/` | Segurar | `/B, F, x` |
| `$` | Direção inclusiva (`$D` aceita DB, D, DF) | `$D, x` |
| `>` | Sem nenhuma outra entrada entre os passos | `F, >F` |
| `N` | Direção neutra (nenhuma direção pressionada) | `N, x` |

## Normais de poder (Soco 3 e Chute 3)

Todo lutador nativo que não declara um golpe em `z` ou `c` ganha quatro normais extras na compilação (`native/power_normals.rs`): `power_punch` e `crouch_power_punch` em `z` (tecla padrão **E**, exibido como *Soco 3*), `power_kick` e `crouch_power_kick` em `c` (tecla padrão **D**, exibido como *Chute 3*). Cada um reaproveita animação, tempo, altura de defesa e `cancels` da normal de chão mais forte da família (`y` e depois `x` nos socos, `b` e depois `a` nos chutes; as versões agachadas usam a normal agachada), com o nome `<nome base> Max`. Os golpes causam 130 % de dano, viram `heavy`, ganham 4 de hit-stun e 2 de hit-stop quando definidos e empurram 25 % mais. Golpes que cancelam na normal base também cancelam na versão de poder, e os novos golpes aparecem na lista de golpes da pausa. Declare um golpe próprio em `z` ou `c` para não usar o automático. Versões aéreas não são geradas aqui.

Todos os lutadores nativos também recebem dois chutes baixos normais na compilação (`native/low_normals.rs`): `lowkick` em `D+a` agachado e `airlowkick` em `D+a` no ar. Eles reutilizam as animações de chute baixo agachado e de chute aéreo do próprio personagem, preservando os quadros de pixel art, e acertam a guarda baixa. A versão aérea avança e desce para alcançar o adversário em distâncias curtas. Se o lutador já declarar um golpe com o mesmo id ou a mesma combinação `D+a` e estado, o golpe declarado é preservado.

## Carregar energia (todo lutador)

Todo lutador nativo pode carregar o medidor: segure **R** (a entrada `s` / Start; para pausar a luta use **Esc** ou **P**). O lutador entra no estado `3920`, repete a animação `powerUp` com um brilho azul e ganha de 9 a 48 de energia por tick (`native/charge_ramp.rs`, enchendo um super de 1000 em cerca de um segundo) até soltar o botão (depois de pelo menos 6 ticks) ou encher o medidor. O estado é `movetype = I`, então um golpe o interrompe, e um lutador com formas ainda se transforma com `T` quando o medidor chega ao custo da forma. O comando é `charge_cmd` (`/s`) e aparece como `Charge Energy` na lista de golpes. A IA embutida só carrega no nível 3 ou mais, com menos de 700 de energia, quando o rival está a mais de 190 unidades e não está atacando.

Um lutador migrado do M.U.G.E.N (com o bloco `mugen`) carrega com o mesmo botão:

| O que o autor deixou no Start | O que o motor faz |
|---|---|
| Uma carga atrás de `power < 0`, rota que nunca abre (os pacotes do Goku, Gohan, Trunks, Cell e Freeza) | Abre o estado de carga do próprio autor, com o visual e os sons dele, e soma a rampa nativa: começa devagar e acelera enquanto você segura |
| Uma provocação (`194` a `199`, ou uma rota com esse nome) | O Start só carrega. A provocação passa para o botão próprio, **F** |
| Combinações como `s+x` | Carrega e mantém `ctrl`, então a combinação continua saindo |
| Nada | Carrega no estado `3920`, com uma pose tirada dos supers do próprio lutador |

A pose vem do desenho que um super de chão mostra no `SuperPause`: o motor fica com os que não têm caixa de ataque, têm os pés no chão e altura parecida com a da pose parada, escolhe o mais equilibrado e largo e faz ele tremer (`crates/native/src/exact/charge_pose.rs`). As ações `195` e `196` nunca entram: num pacote convertido a `195` é a provocação do autor e a `196` pode ser qualquer coisa. Um lutador sem um desenho assim carrega na pose parada.

`abilities.charge` muda isso, como em qualquer lutador nativo. `"charge": { "state": 700 }` aponta para outro estado de carga do pacote. Na tela de toque, segure **KI**. Confira uma pasta de lutadores descompactados com `cargo run --release -p ume-engine --example migrated_charge_check -- <pasta>...`.

**Provocação.** Aperte **F** (configurável em Controles, bit de entrada `k::TAUNT`) no chão e com controle. O lutador faz a provocação do autor quando o pacote tem uma rota para ela; senão, a ação `195`, `181`, `180` ou `190`, a primeira que existir (`crates/engine/src/taunt.rs`). Ele fica aberto a golpes até a pose acabar.

## Habilidades no ar (todo especial e super)

Todo `special` e `super` com `when` ausente ou `"stand"` ganha também uma versão aérea (estado `20000 + estado de chão`, rótulo `State -1, air <nome>`), acionada pelo mesmo comando com o lutador no ar. O lutador flutua no começo do golpe (mantém 40 % do deslize), a gravidade volta a 45 % depois de 12 ticks, o golpe termina no estado de queda do salto (`50`) com controle, e tocar o chão o interrompe com o estado de pouso (`52`). As versões aéreas causam 70 % do dano de chão, os projéteis saem inclinados para baixo (inclinação 0,85) para alcançar um rival no chão, e cada salto permite um especial aéreo (`var(57)`, zerada ao pousar). Agarrões, golpes de voo e golpes com `when: "crouch"` ou `"air"` mantêm suas próprias regras.

## Mecânicas exóticas (`helpers`, `throw` cinemático, `bossRules`, `scripts`)

Qualquer animação em `anims` aceita `"id": 8801` para fixar um número de ação para scripts customizados ou `p2Anim`. Além disso, todo padrão avançado de M.U.G.E.N / Ikemen GO (ZSS) pode ser declarado direto no JSON UMF sem editar Rust:

| Bloco | Substitui no M.U.G.E.N / ZSS | Recursos principais |
|---|---|---|
| `helpers.stand` | `Helper(keyctrl=1)` + `BindToParent` + `HitOverride` manuais | Stand estilo JoJo com hitbox/hurtbox independente, comandos próprios (`input`) ou sincronizados (`triggerMove`), evocação/recolhimento, dreno de barra (`drain`) e transferência de dano (`lifeTransfer`) via `ModifyPlayer` |
| `helpers.clones` | Helpers autônomos de IA | Clones *Kage Bunshin* com IA própria (`count`, `maxActive`, `duration`, `walkSpeed`, `attackRange`, `oneHitPoof`), perseguição, ataques aleatórios e liberdade de câmera (`ScreenBound movecamera = 0, 0`) |
| `moves[].throw` (cinemático) | `TargetState` + `ChangeAnim2` multi-etapa | `p2Anim` (`ChangeAnim2`), `cameraFree`, `camera` (`zoom`, `pos`, `delta`, `delay`, `bound`, `time`, `lag`, `freeze`, `hideUi`, `bars`), coreografia em `steps[]` (`at`, `bind`, `anim`, `p2Anim`, `p2State`, `damage`, `shake`, `facing`, `launch`, `camera`, `flash`, `sound`, `slowmo`, `invert`) e proteção `!GetHitVar(IsBound)` |
| `moves[].cinematic` | Direção cinematográfica em golpes/supers | `letterbox`, `hideUi`, `freeze`, `title`, `camera`, `cuts[]` (keyframes com zoom/pan, flash, shake, `slowmo`, `invert`, `bars`, `lines`, `darken`, `text`) e `finishSlow`; gera `Zoom`, `Cinema`, `SlowMo`, `AssertSpecial`, `EnvColor` e Cut-In anime |
| `bossRules` | Quebra de UI em `[StateDef -4]` via `AssertSpecial` / `Text` / `ModifyPlayer` | `hideHud`, `hideLifeBar`, `hidePowerBar`, `hideTimer`, `freezeTimer`, `texts[]`, `modifyPlayer[]` (`"enemy"` ou próprio chefe), `phases[]` (`lifeBelowRatio`, `when`, `once`, `attackMul`, `defenceMul`) |
| `scripts` | Arquivos `.zss` / `.cns` com `[StateDef -4]` e `map()` | Strings inline `zss` e `cns` (suporta `[StateDef -4]` rodando até durante `SuperPause`, `map(k) := v`, `teamMap(k) := v`), `commands[]` customizados e expansão `@anim(nome)` / `@move(id)` |

### Ferramenta de Debug in-game e CLI

- **In-game (`F2`)**: ativa hitboxes/hurtboxes com preenchimento translúcido, pushbox âmbar, eixo/pivô, vetor de velocidade, linhas de vínculo (`helper`/`target`), barra superior e painel com **4 abas**: `F4` alterna `Overview` / `Vars & Maps` / `Clipboard & HitDef` (`DisplayToClipboard`) / `Console & Engine` (`PrintToConsole` e avisos); `F5` congela a simulação; `F6` ou `.` avança `+1 frame`; `F7` alterna velocidade (`1x`/`0.5x`/`0.25x`/`0.1x`); `F8` alterna camadas de caixas.
- **CLI**: `cargo run --release -p ume-devtools --bin ume-tools -- debug-fight <char1> [char2] [--frames N] [--only-moves] [--json]` inspeciona frame data (`startup`, `active`, `recovery`, alcance), `clipboard`, `console` e eventos cinematográficos.

## Sprites pixel art (opcional)

Se existir `assets/chars/sprites/<id>/`, o lutador é desenhado com arquivos PNG, como os lutadores M.U.G.E.N são desenhados por sprites. Use PNGs transparentes voltados para a direita, com os pés na borda inferior e o mesmo tamanho de tela (400×400 RGBA) em todos os arquivos de um lutador. Gere PNGs de combate faltantes com `generate_image` usando uma âncora canônica em pixel art validada do próprio personagem (nunca use o rig vetorial procedural depreciado).

| Arquivo | Poses que o usam |
|---|---|
| `01_idle` | `idle0`, andar, correr, agachar, defender, pular e toda pose sem arte própria |
| `02_attack1` … `06_victory` | poses de soco, chute, especial, projétil e vitória / provocação |
| `07_idle1`, `08_idle2` | os outros quadros de respiração do `idle` (`idle3` reaproveita `07_idle1`) |
| `09_hit1`, `10_hit2`, `11_hit3` | `hitH1`, `hitH2`, `hitH3` (dano) |
| `12_fall1`, `13_fall2` | `hitAir1`/`fall1`/`trip` e `hitAir2`/`fall2`/`bounce` (lançado ao ar) |
| `14_lie` | `lie`, `dead`, `lose` e toda pose `df*` (nocauteado, com hurtbox baixa e larga) |
| `15_power0`, `16_power1`, `17_power2` | `powerup0`, `powerup1`, `powerup2` (transformação, tecla `T`) |

`meta.json` guarda `{"refHeight": N}`: a altura em pixels do corpo em pé em `01_idle.png`. Toda pose do lutador é escalada para esse corpo medir 100 unidades, então um sprite deitado ou agachado mantém o mesmo tamanho de pixel. Sem ele, cada PNG é escalado a 100 unidades pela própria altura.

Quando `awakeningPalette` altera `hair`, cada sprite define `frames.<nome>.awakeningHair` como `[esquerda, topo, direita, baixo]` em pixels da imagem original. A troca de cabelo fica limitada a esse retângulo; sprites sem retângulo mantêm o cabelo original. O empacotamento web redimensiona essas coordenadas junto com a imagem.

As entradas de `palettes` também valem para esses PNGs: cada pixel é casado com a linha de sombreamento de uma cor declarada em `art.style.colors` e a cor da paleta substitui no mesmo tom. Uma chave de paleta sem entrada correspondente em `art.style.colors`, ou uma cor que nada na arte lembra, fica intocada.

O build web não lê essa pasta do disco. `scripts/build-web.sh` roda `ume-tools pack-sprites` (`crates/devtools`), que grava um `assets/chars/sprites/<id>.pack` por lutador (imagens limitadas a 768 px, 256 cores gravadas como sprites LZ4, veja [Container de Sprites](Container-de-Sprites.md), âncoras do `meta.json` reescaladas) em `web/dist`; o navegador baixa o pack quando o lutador ganha foco na seleção ou é carregado para a luta, e o engine lê pelo mesmo diretório virtual. Se o download falhar, o lutador fica sem arte: a partida espera o pacote e informa a falha.

## Validar

```bash
cargo test --workspace --release
```

Revise a arte dos lutadores com `ume-tools audit-sprites`, que lista poses ausentes e reaproveitadas, ou no próprio jogo.

Os pacotes de sprites do navegador carregam de forma assíncrona. Um pacote novo ou substituído invalida as prévias e todas as paletas em cache do lutador afetado; os demais mantêm seus caches. O carregamento da luta aguarda os pacotes dos lutadores nativos escolhidos e informa falhas de download, em vez de iniciar com uma aparência procedural antiga. Definições nativas importadas sem pacote integrado continuam compatíveis. O navegador só pede ao site os pacotes dos lutadores que já vêm nele; a arte de um lutador instalado sai do próprio arquivo, que fica compactado fora do heap do wasm enquanto ele estiver no elenco.

## Compartilhar um lutador como pacote

Um zip (ou pasta `mugen/`) com um `.json` UMF ao lado de uma pasta `sprites/` com `01_idle.png`, os PNGs das poses e um `meta.json` opcional (`axisX`, `axisY`, `refHeight` por pose) é importado como lutador nativo, sem `.def`. O mercado instala como qualquer outro pacote.

### Paridade com M.U.G.E.N (migração exata)

`tools/mugen2umf convert` transforma uma pasta ou zip M.U.G.E.N nesse pacote com comportamento idêntico. O json leva um bloco `mugen` e `art.type: "mugen"`:

- `mugen.cns`, `mugen.st`, `mugen.stcommon`, `mugen.cmd`: os arquivos de estados e comandos originais, sem alteração.
- `mugen.anims`: cada action do AIR pelo número, com sprite, offset, ticks, flip, blend e alpha, escala, ângulo e todas as caixas Clsn1/Clsn2.
- `mugen.info`, `mugen.mugenVersion`, `mugen.localcoord`: o `[Info]` do `.def` original.
- `mugen.names`: nomes opcionais dos golpes na lista, pela chave do comando.
- `sprites/`: um PNG indexado por sprite do SFF (índices e paleta exatos), `sffpal_<k>.png` com as paletas do SFF, `pal1.act`..`pal12.act`, todos os sons como `snd_g_i.wav` e `meta.json` (eixos, tamanhos e paleta de cada sprite na ordem do SFF).

O motor monta o lutador com o mesmo código de um personagem M.U.G.E.N (`ume_engine::loader::assemble_mugen_char`), então estados, comandos, constantes, animações, paletas e sons são os mesmos. Os campos UMF (`profile`, `series`, falas, `rivals`, `scripts`) ficam por cima. `mugen2umf parity` prova golpe a golpe.

Os `moves` nativos funcionam por cima de um lutador exato: cada `anim` (e o `anim` de projéteis) é o número de uma action M.U.G.E.N (`"anim": "3000"`), e os golpes compilam como os de um lutador nativo, com comandos `m_<id>`, cadeias, agarrões, projéteis e variantes aéreas. Os estados ficam num bloco de 100000 números acima do maior estado original e as rotas do `Statedef -1` rodam antes das originais, então nenhum estado original é substituído. O `parity` compara a parte exata sem eles e os lista em "Added by UMF", jogados pelo input real.

As paletas de SFF v1 seguem o M.U.G.E.N: num SFF de paleta compartilhada (tipo de paleta 1 no cabeçalho), um sprite marcado "mesma paleta" usa a paleta do personagem (o `.act` escolhido), nunca a paleta própria do sprite anterior (em geral o retrato 9000). SFFs de paleta individual continuam herdando do sprite anterior.

**Sprites detalhados (opcional).** Um sprite do `sprites/meta.json` pode apontar para uma imagem mais nítida dele mesmo com `"detail": {"file": "d_s0_0.png", "density": 3}` (de 2 a 4). A engine desenha esse arquivo e o divide pela densidade, então `size` e `axis` continuam com os números do sprite base e nada muda em posição, caixas ou golpes. A imagem precisa ter exatamente `size` vezes `density` e ser indexada com a mesma paleta, para o `RemapPal` e as transformações continuarem funcionando; os tons extras ficam em entradas da paleta que o pacote não usa, em todos os `pal*.act`. O arquivo base continua no pacote: engines sem essa chave desenham ele. Qualquer outra densidade é ignorada.

## Tamanho na luta (todo lutador)

Todo lutador fica em pé com a mesma altura: `STANDING_HEIGHT`, 76 unidades (`crates/engine/src/chardef/stature.rs`).

- **Lutador convertido**: o carregamento mede a ação em pé (ação 0, mediana dos quadros) e multiplica por um só fator tudo o que é do lutador: imagens, caixas de golpe, helpers, projéteis e efeitos. As formas ligadas são medidas uma a uma, então pacotes desenhados em escalas diferentes ficam alinhados.
- **Lutador nativo**: `stats.height` 100 é a altura padrão, e um valor maior ou menor mantém a proporção.
- **Ritmo**: andar, correr e pular mantêm a velocidade e o alcance que tinham na tela. Os golpes acompanham o corpo.
- **Scripts entre dois tamanhos**: um script lê e escreve distâncias na própria unidade. `EnemyNear, Pos X` vem na unidade de quem pergunta, e um inimigo arremessado se move na unidade do script que o arremessou.
- **Imagens de tela cheia**: fundos de super e tudo o que é preso à tela mantêm o tamanho. Uma imagem grande que sai do corpo, como um pedaço de um raio grosso (o eixo fica numa lateral e à meia altura), acompanha o lutador.
- **Gigantes e baixinhos**: `mugen.stature` (0.5 a 1.6, padrão 1) é a altura em relação à padrão, por exemplo `1.3` para um gigante. Ela conta a pose em pé inteira, então uma arma erguida acima da cabeça entra no número.

## Elemento do lutador

O campo opcional `element` aceita `fire`, `ice`, `lightning`, `water`, `earth`, `wind` ou `neutral`. O HUD exibe o elemento ao lado do retrato do lutador, com texto localizado quando o ícone não estiver disponível. O campo não altera o dano nem as regras da luta.
