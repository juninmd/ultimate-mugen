# Histórico de partidas

A tela **Ficha do Jogador** guarda as últimas 10 partidas contabilizadas neste aparelho (`player-card.json`, campo `sets`). Cada entrada registra o resultado (`won`), os ids dos dois lutadores, o modo (`mode`), a duração da partida em segundos (`seconds`) e a data UTC (`date`). Treino e reprodução de replay não entram no histórico.

A aba **Partidas** mostra cada luta com o selo de resultado, os lutadores, o nome do modo, a duração em `mm:ss` e a data. O modo é salvo com `Mode::key` e exibido no idioma atual via `Mode::label`; entradas antigas, salvas antes de `mode`, `seconds` e `date` existirem, continuam carregando e mostram `—` nesses campos.

Código: `src/data/player_card/record.rs`, `src/app/player_card_lists.rs`. Evidência: `UME_SHOTS_ONLY=ficha` grava `ficha-partidas.png`.
