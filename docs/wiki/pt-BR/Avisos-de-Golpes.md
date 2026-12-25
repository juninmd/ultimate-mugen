# Avisos de golpes

Golpes especiais e supers gastam barra (`cost` ≥ 500 ou custo drenado). Quando um deles começa, uma faixa inclinada no rodapé anuncia o lutador e o nome do golpe por cerca de 1,2 segundo e some. A faixa usa a cor do lado, respeita o idioma ativo (traduções de `fighter_lines`) e fica sobre o HUD sem cobrir os pés dos lutadores.

O aviso sai da lista de golpes do personagem (`MoveInfo.state`, `cost`, `drain`) e lê o `state_time` do lutador; não precisa de estado extra por quadro e não altera a simulação nem os replays.

## Como desligar

A opção fica em **Configurações › Acessibilidade › Aviso de golpes** (ou `pausa › Sistema` durante uma luta, já que a mesma tela de Configurações abre pelos dois caminhos). Ela é salva no `tweaks.toml`:

```toml
[accessibility]
move_callouts = false
```

O padrão é `true`. A troca vale no próximo quadro desenhado; a luta em andamento continua igual.

## Evidência

`UME_SHOTS_ONLY=announce` salva `callouts-on.png` (super com a faixa) e `callouts-off.png` (o mesmo momento com a opção desligada), junto com as capturas de round/K.O./vitória.
