# Histórico de partidas

A tela **Ficha do Jogador** guarda as últimas 10 partidas contabilizadas neste aparelho (`player-card.json`, campo `sets`). Cada entrada registra o resultado (`won`), os ids dos dois lutadores, o modo (`mode`), a duração da partida em segundos (`seconds`) e a data UTC (`date`). Treino e reprodução de replay não entram no histórico.

A aba **Partidas** mostra cada luta com o selo de resultado, os lutadores, o nome do modo, a duração em `mm:ss` e a data. O modo é salvo com `Mode::key` e exibido no idioma atual via `Mode::label`; entradas antigas, salvas antes de `mode`, `seconds` e `date` existirem, continuam carregando e mostram `—` nesses campos.

Código: `src/data/player_card/record.rs`, `src/app/player_card_lists.rs`. Evidência: `UME_SHOTS_ONLY=ficha` grava `ficha-partidas.png`.

### Recordes pessoais

A tela de resultados guarda um recorde pessoal por modo e lutador vencedor em `results-best.txt` (ao lado do executável no desktop, `localStorage` na web), com chave `modo:lutador` via `Mode::key`. A ordem de nota é `S > A > B > C`; empates desempatam por maior combo e depois por tempo menor. O primeiro resultado ou qualquer melhoria exibe uma faixa dourada `NOVO RECORDE PESSOAL` acima do banner e uma faixa dourada no bloco da nota; resultados seguintes mostram a pílula persistente `MELHOR`. Código: `src/app/results_record.rs`. Evidência: `UME_SHOTS_ONLY=results-record` grava `pb-1-new-record.png` e `pb-2-repeat-no-record.png`.
