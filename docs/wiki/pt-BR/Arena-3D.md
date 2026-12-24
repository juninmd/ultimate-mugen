# Arena 3D

[English](../Arena-3D.md) · **Português (BR)**

`Arena 3D` no menu principal é um modo à parte: dois lutadores 3D em um ringue redondo, com movimento livre em profundidade e câmera 3D. Ele tem regras próprias e não usa o plano 2D das lutas, então nada aqui muda os outros modos.

- **Ringue:** *Olho da Maré*, um disco sobre o mar com seis pilares. Um pilar cai com duas ondas, um especial ou um lutador jogado contra ele, que leva dano extra.
- **Lutadores:** **Alvor**, autômato da primeira maré (especial *Maré Rompente*), e **Véspera**, autômata do último sol (especial *Brasa Final*). Eles só existem neste modo e não entram no elenco 2D.
- **Luta:** vence quem ganhar dois rounds de 90 segundos. O rival pode ser Treino (tempo e vida não acabam), Fácil, Normal ou Difícil.

## Controles

As direções seguem a câmera: para cima anda até o rival, esquerda e direita giram em volta dele.

| Ação | Teclado (padrão) | Controle | Toque |
|---|---|---|---|
| Golpe, até três seguidos | `Q` | X | GOLPE |
| Pesado, quebra a guarda | `W` | Y | FORTE |
| Onda (gasta energia) | `S` | B | ONDA |
| Pulo | `A` | A | PULO |
| Esquiva, segure para correr | `E` | RB | ESQ. |
| Defesa, em cima da hora é perfeita | `D` | LB | DEF. |
| Especial (energia cheia) | `V` | RT | ESP. |
| Trocar câmera | `T` | Select | CÂM. |

As teclas são as do jogador 1 em *Controles*, então uma troca lá também vale aqui. `Esc`, `P`, `Enter` ou Start pausam.

**Duas câmeras.** *Atrás do lutador* e *Lateral*. A inicial é escolhida antes da luta e o botão de câmera troca a qualquer momento.

## Código

| Caminho | Responsabilidade |
|---|---|
| `crates/arena3d` | Regras, golpes, CPU e andamento da luta (`World`, `Bout`). Rust puro, com semente, sem GPU |
| `crates/arena3d-view` | Animação, tecido da capa, rastro da lâmina, faíscas, câmeras e reações. Transforma um `Bout` em `Scene` |
| `crates/render/src/scene3d` | O passe na GPU: profundidade, um mapa de sombra, cel shading, água e brilho. Roda antes do lote 2D (`ume_shell::quad::set_backdrop`) |
| `src/app/arena3d/` | Tela de escolha, placar, pausa, resultado e sons |
| `assets/arena3d/` | Três GLB e dois retratos, 1,6 MB. Embutidos no desktop, baixados ao abrir o modo na web |
| `tools/arena3d/` | Gera os GLB |

- O modo fica atrás da feature `model3d`, ligada por padrão. Sem ela, a entrada do menu avisa que a versão veio sem a arena.
- Na web, abra direto com `?tela=arena3d`.
- Gráficos leves (*Lite*) também desligam sombras e suavização aqui, e *Reduzir movimento* tira os tremores e o close do especial.
- Regra de arte: os lutadores do elenco 2D continuam só em PNG. Estes dois são modelos 3D porque o modo foi pedido em 3D.

## Adicionar um lutador

1. Exporte um GLB com o esqueleto da Universal Animation Library, da Quaternius. Os clipes são compartilhados: só `alvor.glb` os carrega.
2. Crie um `Hero` em `crates/arena3d-view/src/looks.rs` (cores, brilho, nome) e aponte o arquivo em `Kit::read`, `crates/content/build.rs` e `src/app/arena3d/assets.rs`.
3. Dê um nome de especial e um título em `src/app/arena3d/calls.rs`.

O passo a passo para gerar os arquivos de novo e os testes estão na [página em inglês](../Arena-3D.md#add-a-fighter).
