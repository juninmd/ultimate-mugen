# Câmeras cinematográficas

A abertura de cada round, o nocaute e a pose de vitória rodam uma tomada curta feita de batidas (beats). A tomada é uma função pura do relógio da luta, então replays e rollback continuam determinísticos.

| Seção | Quando | Tomada padrão |
|---|---|---|
| `[[intro]]` | round 1, até a introdução acabar ou ser pulada | retrato do P1, desliza até o P2 e abre para os dois |
| `[[round]]` | do anúncio do round em diante, a partir do round 2 | os dois lutadores, voltando à câmera de jogo |
| `[[ko]]` | do nocaute até a pose de vitória | os dois lutadores, depois o vencedor |
| `[[victory]]` | a pose de vitória | o vencedor, aproximando devagar |

O nocaute segue para a pose de vitória sem voltar à câmera de jogo, e um escurecimento curto esconde o salto para o round seguinte. Fim de tempo e empate não têm tomada de nocaute, e lutas com mais de dois lutadores mantêm a câmera de jogo.

- Enquadramento: a câmera centraliza o lutador e mantém os pés perto da base da tela. O `zoom` é um pedido: um lutador alto, uma pose alta ou uma dupla afastada recebe um zoom menor para nada ser cortado. A borda do cenário continua limitando o quanto a câmera anda.
- As batidas ficam em `assets/cinematic.toml`. Uma cópia chamada `cinematic.toml` ao lado do arquivo de configurações substitui as seções que definir; um arquivo inválido é ignorado.
- Os campos de cada batida estão em [Cinematic cameras](../Cinematic-Cameras.md).
- Reduzir movimento desliga zoom, deslocamento, tremor e órbita; o escurecimento entre rounds continua.
