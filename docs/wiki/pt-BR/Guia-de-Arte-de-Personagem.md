# Guia de arte de personagem: sprites, animações, hit boxes, efeitos

Resumo de como lutadores 2D são feitos (prática M.U.G.E.N / Ikemen GO) e como esta engine aplica. Fontes:
[formato AIR](https://www.elecbyte.com/mugendocs-11b1/air.html) e
[tutorial de caixas de colisão](https://www.elecbyte.com/mugendocs-11b1/tutorial2.html).

## Sprites

- Um canvas consistente por lutador e um **eixo nos pés** em todo frame; eixo que varia faz o lutador tremer ou flutuar.
- Nativos: canvas 400×400 RGBA, eixo `(200, 392)`, `refHeight` 320. `refHeight` é a escala: o mesmo personagem tem a mesma altura em todos os frames de um loop.
- Pose no chão (idle, walk, run, turn, land, getUp): o pixel opaco mais baixo fica na linha do eixo.

## Animações

- Tempo nos dados da animação (ticks). Ataque = antecipação, ativo e recuperação, cada um com arte própria.
- Loops fecham: o último frame segue no primeiro com a mesma escala e linha do chão.
- Nunca ponha a caixa de ataque no primeiro frame.

## Hit boxes

- `Clsn2` (hurt) vale para a animação toda; `Clsn1` (ataque) só nos frames ativos e dentro do alcance da hurt para permitir trocas.
- Em dados nativos, `hits[].at` é o frame (base 1) que carrega `hit`; `ume-tools audit-moves` confere.

## Efeitos

- Faíscas e flashes ficam acima dos lutadores, normalmente aditivos, curtos e alinhados ao hit-pause. São renderizados pela engine, nunca embutidos no sprite.
