# Quadros de efeito

Os lutadores são desenhados apenas por sprites PNG em pixel art (`assets/chars/sprites/<id>/`). A única arte desenhada pelo motor são os efeitos de projétil e faíscas abaixo.

Um quadro com `effect` desenha um efeito no lugar do corpo. Use em projéteis e faíscas.

```json
{ "effect": { "type": "slash", "size": 26, "color": "#ff3a5c", "color2": "#ffd0d8", "phase": 0 }, "ticks": 3 }
```

| `type` | Formato |
|---|---|
| `orb` (padrão), `burst` | Bola de energia / explosão |
| `dragon` | Dragão de energia voltado para frente, com corpo em movimento |
| `beam` (`length`) | Raio horizontal |
| `pillar` (`length`) | Coluna vertical |
| `shockwave` | Onda no chão |
| `slash`, `wave`, `water` | Corte em arco |
| `kunai`, `shuriken` | Arremessáveis |
| `ice`, `fire`, `darkfire`, `lightning`, `petal` | Elementos |

Sem `color`, o efeito usa a cor `energy` da paleta. A caixa de acerto do efeito é gerada sozinha a partir do formato.

## Efeitos em pixel art por elemento

`"type": "pixel"` desenha a forma em baixa resolução, com rampa de cinco tons e pontilhado, para combinar com os sprites em pixel art. Cada tom é mais transparente que o de dentro, então os lutadores continuam visíveis atrás do efeito; `earth` é rocha e cobre mais. `shape` escolhe a silhueta e `element` escolhe como ela se move e se desfaz.

```json
{ "effect": { "type": "pixel", "shape": "crescent", "element": "dark", "color": "#ff3a5c", "size": 26, "phase": 0.25 }, "ticks": 3 }
```

| `shape` | Uso | Fases |
|---|---|---|
| `orb`, `beam` (`length`), `crescent`, `wave` | Projéteis | Em laço: `0`, `0.25`, `0.5`, `0.75` |
| `owl` | Coruja de luz planando, com as asas batendo conforme a `phase` | Em laço |
| `vortex` (`length`) | Coluna de vento ou água | Em laço |
| `charge` | Energia se juntando antes do golpe | Em laço ou uma vez |
| `impact`, `slash` | Explosão de acerto, arco de lâmina | Uma vez, de `0` a cerca de `0.9` |
| `pillar` (`length`), `bolt` (`length`), `ring`, `dust` | Erupção no chão, raio, anel de choque, poeira | Uma vez |

`element` é `fire`, `ice`, `lightning`, `water`, `earth`, `wind`, `light` (padrão) ou `dark`. `color` troca a rampa do elemento e mantém o movimento. `"nohit": true` tira a caixa de acerto, para efeitos criados por `vfx`. As formas de chão (`wave`, `pillar`, `vortex`, `bolt`, `ring`, `dust`) ficam apoiadas no eixo do quadro.

A imagem só é pintada quando o quadro aparece pela primeira vez, então um lutador com muitos efeitos não demora mais para carregar.
