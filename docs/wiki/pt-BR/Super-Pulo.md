# Super Pulo

[English](../Super-Jump.md)

Aperte baixo e depois cima e qualquer lutador dá o super pulo. Vale igual para os lutadores originais, para os pacotes UMF e para os personagens importados do M.U.G.E.N, sem declarar nada.

| | Comando |
| --- | --- |
| Reto para cima | baixo, cima |
| Para frente ou para trás | baixo, depois cima com a direção segurada |
| Modo história | baixo, depois o botão de pulo |
| Arena 3D, câmera de lado | baixo, depois o botão de pulo |
| Arena 3D, câmera atrás do lutador | um passo para trás, depois o botão de pulo |

O cima precisa vir até 14 ticks (cerca de um quarto de segundo) depois de soltar o baixo. Segurar cima, ou demorar no segundo toque, continua sendo o pulo comum.

## Alcance

A altura e a distância crescem juntas, de 3 a 10 vezes o pulo do próprio lutador, com a força do lutador: nível (`stats.attack`) × vida ÷ 1000.

| Força | Alcance |
| --- | --- |
| 50 ou menos | 3× |
| 80 | 4,4× |
| 100 | 5,3× |
| 150 | 7,7× |
| 200 ou mais | 10× |

Para mudar o alcance de um lutador, mude `stats.attack` ou `stats.life`, ou `data.attack` e `data.life` de um M.U.G.E.N importado. A gravidade não muda, então um pulo 5 vezes mais alto dura um pouco mais que o dobro.

## Regras

- Golpes e especiais funcionam no ar como em qualquer pulo. A subida acaba assim que o lutador ataca ou é atingido.
- O pulo no ar só é aceito quando não vai frear a subida.
- O personagem que já traz um super pulo próprio no mesmo comando mantém o estado, a animação e os efeitos dele e ganha este alcance.
- O personagem com um golpe em baixo, cima e um botão não o perde: o toque rápido espera 6 ticks pelo botão antes de virar super pulo.
- O personagem que proíbe pular (`AssertSpecial NoJump`) não dá super pulo.
- Projéteis lançados lá do alto não somem pelo limite de altura contado a partir do chão.

## Câmera

A câmera sobe com quem pulou para além do topo do cenário, onde o céu continua na cor do fundo. Uma seta na borda aponta quem ficou fora da tela. `Match::sky_lift` é quanto a imagem passou do cenário; `camera.y` nunca sai dos limites do cenário, então scripts que leem a câmera não notam diferença.

Código: `crates/engine/src/super_jump.rs`, `crates/engine/src/super_jump/sky_camera.rs`, `src/render/high_sky.rs`, `src/render/off_screen.rs`. Testes: `cargo test -p ume-engine --test it super_jump::`.
