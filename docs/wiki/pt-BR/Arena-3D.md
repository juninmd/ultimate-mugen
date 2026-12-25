# Arena 3D

[English](../Arena-3D.md) · **Português (BR)**

`Arena 3D` no menu principal é uma luta normal em um ringue redondo visto por uma câmera 3D. Todo o elenco pode entrar: lutadores 3D, os originais e qualquer M.U.G.E.N importado, dos dois lados. A luta roda no mesmo motor dos outros modos, então comandos, cancelamentos, projéteis, helpers, supers e transformações são os do próprio lutador.

- **Ringue:** *Olho da Maré*, um disco sobre o mar com seis pilares. Os pilares são só cenário: um deles afunda quando um lutador chega perto.
- **Lutadores 3D:** o modo abre com **Alvor** (água) e **Véspera** (fogo). O Ichigo e qualquer outro lutador com [modelo 3D](Modelo3D.md) também se movem como modelo. Eles estão no elenco normal e lutam nos modos 2D também.
- **Lutadores de sprite:** aparecem como cartões em pé no chão, sempre virados para a câmera, com projéteis e efeitos na profundidade certa. Um M.U.G.E.N pequeno cresce para ficar ao lado de um lutador 3D, até 2,2 vezes: sprite, caixas de colisão, velocidade e efeitos crescem juntos, então os golpes mantêm a proporção.
- **Rodear:** os dois sempre se encaram. Andar de lado gira a linha entre eles, um projétil segue a linha em que foi lançado e a esquiva lateral sai dela.

## Controles

As direções seguem a câmera.

| Ação | Teclado (padrão) | Controle | Toque |
|---|---|---|---|
| Chegar perto, recuar e rodear | Setas | Direcional | Direcional |
| Pulo | `Z` | R2 | PULO |
| Esquiva lateral | `X` | R1 | ESQ. |
| Defesa | `C` | L1 | DEF. |
| Trocar câmera | `F` | L2 | CÂM. |

Golpes, especiais, despertar e os atalhos de `1` a `4` são os mesmos dos outros modos. As teclas mudam em *Controles*: pulo e esquiva são as duas ações *Andar (Story)* e a câmera é a *Troca (Tag)*.

**Duas câmeras**, trocadas a qualquer momento da luta:

- *Atrás do lutador*: para cima anda até o rival, esquerda e direita rodeiam.
- *Lateral*: esquerda e direita andam na linha, cima e baixo rodeiam. Baixo e cima continuam valendo para comandos como `↓ ↘ →`.

## Código

| Caminho | Responsabilidade |
|---|---|
| `crates/engine/src/ring3d.rs` | O ringue dentro do `Match` (`Match::enable_ring3d`): o eixo da luta gira no disco, passos laterais, esquiva, borda, movimentação da CPU, tamanhos |
| `src/session/ring_input.rs` | Transforma o que o jogador vê em comando do motor |
| `src/render/ring.rs`, `src/render/projector.rs` | Ordena e desenha sprites, projéteis e efeitos em cartões |
| `src/ring3d/` | Escolha da câmera, lutadores com modelo e a ponte com o crate de visão |
| `crates/arena3d-view` | Câmeras, poses do modelo para a GPU, tecido da capa, rastro da lâmina, pilares |
| `crates/render/src/scene3d`, `crates/render/src/card.rs` | O passe de GPU (profundidade, um mapa de sombra, sombreado de desenho, água) e os cartões projetados |
| `src/app/arena3d.rs` | Entrada do menu, preparo da luta e dica |
| `assets/arena3d/arena.glb` | O ringue. Embutido no desktop, baixado quando o modo abre na web |

- O modo fica atrás da feature `model3d`, ligada por padrão. Sem ela, o menu avisa que a versão vem sem a arena.
- Links na web: `?tela=arena3d` abre a escolha de lutadores, `?p1=alvor&p2=kaito&modo=arena3d` começa uma luta.
- Gráficos baixos (*Lite*) desliga sombras e suavização aqui também, e *Reduzir movimento* tira os tremores e os closes da câmera.

## Refazer os modelos

Descompacte os dois pacotes da Universal Animation Library como `a1.glb`, `a2.glb` e o segundo corpo como `f.glb`. Depois:

1. `python3 tools/arena3d/clips/build_glb.py <pacotes> <trabalho>`, `npm i three` e `node tools/arena3d/fighters.mjs <trabalho> <corpos>` gravam os dois corpos.
2. `python3 tools/retarget/library_rig.py <pacotes> <base.glb> --bare` grava a biblioteca de clipes.
3. `tools/arena3d/roster.sh <corpos> <base.glb> <kits> <saida>` grava o Alvor e a Véspera a partir dos kits. Os kits e os zips prontos moram no repositório dos lutadores ([Pacote de conteúdo](Pacote-de-Conteudo.md)).
4. `node tools/arena3d/arena.mjs assets/arena3d` grava o ringue.

## Testes

- `cargo test -p ume-engine --test it ring3d` para as regras e `cargo test -p ume-arena3d-view` para a visão.
- `UME_SHOTS_ONLY=arena3d ultimate-mugen --shots <pasta> --mute` captura o menu, a escolha e uma luta de CPUs, e mostra o custo por quadro. `UME_ARENA3D_P1`, `UME_ARENA3D_P2` (final do id, como `ichigo3d` ou `kfm.def`), `UME_ARENA3D_CAMERA=side`, `UME_ARENA3D_FRAMES` e `UME_ARENA3D_EVERY` escolhem o que gravar.
- `node scripts/web/arena3d-smoke.js web/dist` luta no Chromium com as duas câmeras.
