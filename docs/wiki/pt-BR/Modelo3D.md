# Lutadores 3D

Status: entregue atrás da feature `model3d` do Cargo, ligada por padrão. Rollback: tirar `model3d` de `default` no `Cargo.toml` raiz; o jogo volta a desenhar os sprites 2D do doador e esconde a categoria 3D.

## Princípio

A simulação continua 2D. Hitboxes, física, máquina de estados e rollback nunca leem o modelo. Um lutador 3D é um lutador UMF completo, com golpes, caixas, sons e voz próprios, cujo desenho é trocado por um modelo GLB, então um lutador 3D luta contra um 2D com as mesmas regras. O modo leve (`lite::scale() < 1`) desenha o modelo com uma amostra por pixel.

## Pipeline

1. `Model::from_glb` lê o `.glb` (parser próprio sobre `serde_json`, texturas PNG via `png`).
2. `StateMap` (JSON) liga nomes de anim nativos (`anims`) ou faixas de estado MUGEN (`states`) a um clipe, loop, velocidade e `start` (segundo do clipe em que o golpe começa, padrão 0). Um clipe em laço com velocidade negativa toca de trás para frente.
3. A pose é função pura de `anim_no`/`anim_elapsed` (ou `stateno`/`statetime`), skinning na CPU, seguro para rollback. A luta desenha a pose do fim do tick (`end_of_tick` em `src/model3d/pose_pick.rs`), para o congelamento do golpe parar no golpe e não no preparo: se o quadro de acerto abre no tick `n`, a arma deve estar à frente `n + 1` ticks depois do início.
   - Na luta, `src/model3d/fade.rs` mistura a última pose do clipe anterior com o novo em 4 ticks (`Model::pose_blend`), então golpe interrompido, golpe encadeado ou reação a golpe não pulam mais de pose em um quadro. Só guarda o clipe anterior de cada lutador para desenhar; a simulação nunca lê isso, então o rollback continua seguro.
4. `Model::project` usa câmera ortográfica no plano da luta, sombreamento Lambert e triângulos de trás para frente, desenhados com `ume_shell::quad::draw_mesh` agrupados por textura.

## No jogo

- `src/model3d.rs` é a fachada (`draw`, `draw_fit`, `is_3d`, `portrait`); `src/model3d/specs.rs` encontra os modelos, embutidos ou importados.
- Luta: uma linha em `render.rs`. Painéis de seleção, versus e resultado: `draw_fit` dentro de `draw_char_fit`. Tiles e loading usam `portrait`.
- A seleção tem a categoria `3D`.
- A forma despertada troca para o segundo modelo (Ichigo: Hollow Total).
- `src/model3d/aura.rs` desenha os efeitos só do 3D: rastro do `AfterImage` em cópias aditivas do quadro atual (Shunpo carmesim, Sonido dourado na forma Hollow) e uma barreira de reiatsu na defesa (estados 120-155) que pisca ao bloquear (150-155).

## Tecido

`springs` no `model.json` lista cadeias de ossos pelo nome do nó (`chains`, da raiz para a ponta) com `stiffness`, `damping`, `gravity` e `inertia`. `ume_model3d::Springs` trata cada ponto da cadeia como partícula Verlet puxada para a pose animada, mantém o comprimento dos ossos e gira cada osso para a sua partícula; `inertia` define quanto o próprio movimento do lutador no cenário arrasta a cadeia para trás. `src/model3d/cloth.rs` roda uma vez por tick de jogo para cada lutador, recomeça depois de um salto de tempo (início de round, rollback) e nunca alimenta a simulação. Modelo sem `springs`, ou com nomes que não batem (a forma Hollow), é desenhado como antes. O Ichigo usa isso nas cinco abas do sobretudo.

## Rastro da espada

`blade` no `model.json` descreve o fio da arma: `node` (o osso ou o nó da malha que a segura), `from` e `to` (dois pontos do fio no espaço desse nó, `to` é a ponta) e `color`. Durante um ataque, `src/model3d/trail.rs` amostra o mesmo clipe até 6 ticks antes e preenche a área que o fio cruzou, leve e sumindo com a idade; lâmina lenta não deixa nada. É função pura do clipe e do tick, então não guarda memória e para junto com o congelamento do golpe. O modo de qualidade baixa que desliga as imagens residuais também desliga o rastro. Modelo sem o nó (outra forma, sem espada) fica sem rastro.

## Arquivos

O zip de um lutador 3D traz estes arquivos em `sprites/`. Todo lutador que os tiver é desenhado em 3D, inclusive os importados, sem mudança em Rust.

| Arquivo | Conteúdo |
|---|---|
| `model.json` | `height` e `awakenedHeight` em pixels do cenário, e o mapa de clipes (`fallback`, `anims`, `states`), e `springs` (ver Tecido) e `blade` (ver Rastro da espada) opcionais |
| `model.glb` | O modelo |
| `model_awakened.glb` | Segundo modelo, opcional, para a forma desperta |
| `model_portrait.png` | Retrato para os quadros e o carregamento |

Na [Arena 3D](Arena-3D.md) o mesmo modelo é desenhado em resolução cheia. O `model.json` pode levar `look` com as cores `glow`, `rim`, `outline`, `cloth` e `clothEdge` (hex) para ela.

Os lutadores 3D são zips do repositório dos lutadores. Nenhum precisa de outro lutador: o zip leva tudo o que ele usa.

## Ferramentas

`tools/retarget` (Python, só stdlib): `retarget.py` aplica os clipes de `clips.json` num rig de `rigs.json`; `autorig.py` cria esqueleto e pesos para malha sem rig; `keyposes.py <in.glb> <out.glb> <rig>` aplica os clipes feitos à mão de `keyposes.json` (postura Bankai, sequência de espada, Getsuga com preparo, carga e disparo, Juujishou, Shunpo, Cero, defesa e pose de vitória), com direções de membros em `[azimute, elevação]` e `bladeR` resolvido por `blade_solve.py` para apontar a Zangetsu, gravados a 60 quadros por segundo (`FPS` em `retarget.py`) para não pular chaves curtas, e `cloth` (0 a 1) numa pose faz o tecido solto girar junto com a parte do corpo que o guia: sem ele para pose em pé, em que o tecido pende, e 1 para pose deitada; `motion.py` é a camada de movimento que `keyposes.py` aplica em todo clipe feito à mão, para as poses não chegarem todas no mesmo quadro: o peito vem 2 quadros depois do quadril, a cabeça 4, o braço esquerdo 3 e o braço da espada 1; uma mola amortecida (`OMEGA` por parte do corpo, `ZETA` 0,5) dá um pequeno passar do ponto e voltar; clipes cuja primeira e última chave são a mesma pose fecham o loop sem emenda e ganham uma respiração lenta no peito, na cabeça e no braço livre. Quadril e pernas ficam como estão para os pés não deslizarem. `keyposes.py ... --stiff` grava sem ela (a saída antiga, idêntica byte a byte); `grip.py <in.glb> <out.glb> <rig>` fecha a mão direita em volta do cabo da espada (rigs com `grip` em `rigs.json`; a esquerda fica relaxada) gravando a rotação de repouso dos dedos, sem dados de animação, e roda depois de `keyposes.py` no `model.glb`. Folha de clipes: `cargo run --release -p ume-model3d --example clip_sheet -- <modelo.glb> <saida.png> Clip1,Clip2 <quadros>`. Retrato: `cargo run -p ume-model3d --example portrait`. Vozes: `tools/voices/generate.py <id>` (grava os arquivos de voz daquele lutador).

## Lutadores montados com animações prontas

`tools/retarget/library_rig.py` e `tools/roster3d` montam um lutador em que o esqueleto e os clipes vêm da mesma biblioteca, então nada é adaptado de um corpo para outro e nenhuma pose é feita à mão. A biblioteca é a Universal Animation Library 1 e 2 do Quaternius (CC0); as duas têm a mesma pose de repouso. Descompacte os dois pacotes numa pasta e rode `npm i --no-save three@0.188 meshoptimizer@1.3` antes do passo 2.

1. `python3 tools/retarget/library_rig.py <pacotes> <base.glb> --bare` junta num GLB os clipes listados em `library.json`. Também grava `<base>.motion.json`: o deslocamento de cada clipe, tirado do osso raiz.
2. `node tools/roster3d/build.mjs <base.glb> <pasta>` simplifica o corpo, pinta por região de osso e adiciona máscara, equipamento, tecido e lâmina. Grava o modelo base e o despertado. Depois, `python3 tools/roster3d/pack.py <glb>...` compacta os dois.
3. `python3 tools/roster3d/kit.py <kit.json> <base.motion.json> <pasta>` grava o arquivo UMF e o `model.json`. O kit entra por cima do `base.json`, que guarda os quadros neutros, as caixas do corpo e os tempos dos golpes de todo lutador 3D, então o arquivo UMF gerado não depende de outro lutador. Ainda faltam os sons e a voz: liste os `snd_200_*` e `snd_210_*` no `meta.json` e rode `VOICE_CAST=<voices.json> tools/voices/generate.py <id>`. O `timing.json` marca onde cada golpe começa, acerta e termina dentro do clipe. Dessas marcas saem os quadros do golpe, o `start` do clipe e a velocidade, que segue a curva de deslocamento para os pés não deslizarem.

Três lutadores são feitos assim, e um deles usa a forma `owl` de [Efeitos](Efeitos.md). Os kits moram no repositório dos lutadores, junto dos zips.

## Cenário 3D: Aeroporto

`airport3d` ("Aeroporto 3D — Pôr do Sol") é um fundo 3D ao vivo atrás da mesma feature `model3d`: sem a feature o cenário some, sem outra mudança.
- `assets/model3d/airport.glb` (128 KB) é gerado por `python3 tools/airport/build.py <saida.glb>` (só stdlib): aviões, terminal com fingers, torre de controle, pista, morros, nuvens e sol. Sem arte de terceiros.
- Clipe `ambient` (loop de 40 s): um jato pousa na pista ao fundo, outro taxia no pátio e um trator de bagagem cruza a vaga.
- `Model::project_scene` (`crates/model3d/src/perspective.rs`) projeta em perspectiva (corte de plano próximo, Lambert plano, neblina por vértice, céu em gradiente) no mesmo `Raster` com z-buffer dos lutadores.
- `src/model3d/airport.rs` renderiza 480x270 (320x180 no modo lite) a 30 Hz numa textura; com "fundo" desligado no lite aparece uma imagem estática da mesma cena.

## Golpes do Ichigo

Pulos: `D, U` ou `U, U` super pulo (também no ar), dois pulos aéreos, três dashes aéreos. Especiais: Getsuga Tenshou (`~D, DF, F, x`), Getsuga carregado (`~D, DB, B, y`, segure `y`; 45 ticks para a onda máxima), Shunpo (`~D, DB, B, b`, rastro de Sonido na forma Hollow), Shunpo Rush, Hollow Cero (`~D, DB, B, a`, segure `a`; 40 ticks para o raio grande), Getsuga Juujishou, Kuro Getsuga, Hollow Rampage; Hollow Total adiciona Cero Oscuras. A carga usa o campo `holdRelease` (ver [Personagem UMF](Personagem-UMF.md)).

## Créditos

Os créditos do lutador estão no `ATTRIBUTION.md` do zip dele; os do aeroporto, em `assets/model3d/ATTRIBUTION.md`.
