# Seleção de personagens

Resumo em português de [Character-Select](../Character-Select.md).

- Pesquisa: grade central compacta, cor por jogador (azul P1, vermelho P2), retrato grande do lutador sob o cursor, confirmação com feedback claro, slots de equipe, cenário na mesma tela, tamanho comparável entre lutadores.
- Design: painéis de vidro iguais ao menu e à HUD, retrato grande com brilho na cor do lutador, cursor suave com cantos e etiqueta P1/P2/CPU, até 5 slots de equipe, cenário no cabeçalho (`[` e `]`).
- Paletas: linha de 12 amostras numeradas sob cada painel; `,` / `.` trocam, `P` sorteia e o clique escolhe direto. Cada lado e cada membro de equipe guardam a própria paleta; a última paleta de cada jogador fica salva em `ultimate-mugen.cfg` (`pal1`, `pal2`) e nos replays.
- O nome embaixo da imagem é o nome inteiro, até 20% menor para caber e cortado com reticências quando ainda não cabe. Lutadores com a mesma primeira palavra no nome deixam de parecer iguais.
- Navegação pela grade por coluna: `Cima` e `Baixo` mantêm a coluna e caem no quadro mais próximo da linha de destino, então uma última linha mais curta nunca trava nem pula o cursor. `PgUp`/`PgDn` andam uma página, `Home`/`End` vão aos extremos, a roda rola por linha e `R` sorteia um quadro.
- Rosto nas miniaturas: um retrato que já mostra o rosto é desenhado inteiro. Um retrato de corpo inteiro (200 px ou mais de altura, fundo quase todo transparente) é enquadrado em cabeça e ombros, porque a figura inteira fica com poucos pixels de largura. `src/app/portrait_bust.rs` acha o enquadramento uma vez por imagem, ignorando objetos finos acima da cabeça, como uma lança. Vagas de time, cartão do jogador e torneio usam o mesmo enquadramento. A imagem não muda.
- Um retrato desenhado menor que o próprio tamanho é reduzido por média e filtrado antes (`src/app/portrait_shrink.rs`), então uma imagem de 420 px não vira ruído em uma miniatura de 60 px. Retratos no tamanho original ou maiores seguem com pixels nítidos.
- A marca MUGEN fica no canto inferior direito da imagem, acima do nome, no lugar da bandeira dos outros lutadores, para não cobrir o rosto.
- Tamanho uniforme: `draw_char_fit` encaixa a caixa envolvente da animação parada num quadro fixo, calculada uma vez por lutador. Sprites e cenários nunca são alterados.
- Retratos: só as miniaturas visíveis são decodificadas, por no máximo 4 ms por quadro (`src/app/select_thumb.rs`). A grade se completa em poucos quadros, também com o cursor em movimento.

## Notas, cartas e ordenação

Cada lutador tem quatro notas de 0 a 99 e uma geral, calculadas em `src/app/rating.rs`:

| Nota | De onde vem |
| --- | --- |
| **FOR** (força) | `stats.attack`, o nível do lutador. Um lutador M.U.G.E.N importado usa `data.attack` |
| **VID** (vida) | `data.life` |
| **VEL** (velocidade) | `velocity.walk.fwd.x`, levada para uma tela de 320 de largura, então um lutador HD com o mesmo passo recebe a mesma nota |
| **POD** (poder) | dano do super mais forte: `stats.superDamage`, ou a soma de golpes, projéteis e agarrão do melhor golpe `super` vezes o ataque da luta |

Geral = 35% força + 35% poder + 20% vida + 10% velocidade. Cada nota segue a própria curva, então lutadores próximos ainda recebem números diferentes. Os ajustes de ataque, vida e velocidade do jogador mudam as notas. Um lutador convertido pode ter um `data.attack` longe do nível, porque o autor original escreveu golpes pequenos ou grandes: os menus, o super pulo e a roda de transformações usam o nível (`CharDef::force`), e a luta usa `data.attack`.

Onde as notas aparecem:

- O painel do lutador sob o cursor, a ficha e a busca mostram a geral e as quatro notas (`src/app/rating_badge.rs`).
- Cada cartão da grade tem uma barra dourada fina na borda inferior com a geral.
- Os modos de equipe mostram a média do time escolhido ao lado dos espaços.
- `C`, ou o chip COMPARAR CARTAS, abre as cartas dos lutadores (`src/app/select_compare.rs`): duas cartas, bronze, prata, ouro ou lenda, e quem leva vantagem em cada nota. Esquerda e direita trocam o lutador, cima e baixo mudam de carta, `Enter` leva o cursor até o lutador da carta ativa e `Esc` volta.
- A tela de versus mostra o placar (`src/app/versus_score.rs`): as duas gerais, a vantagem e as quatro notas lado a lado. Em lutas de equipe ele compara a média dos dois times, e cada retrato da faixa do time tem a própria geral.

A tecla `O` alterna a ordem: elenco, geral, vida, velocidade e nome. Os números vêm dos dados do personagem, sem carregar a prévia, e são calculados uma vez. Detalhes em [Character-Select](../Character-Select.md).

### Regras da luta antes de começar

Aperte `T` ou clique no chip REGRAS acima de COMPARAR CARTAS para ajustar a próxima luta sem sair da seleção (`src/app/select_rules.rs`). A janela lista tempo do round (99, 60, 30 segundos ou infinito), rounds para vencer (melhor de 1, 3 ou 5), vida dos lutadores (50% a 200%), velocidade do jogo (75% a 130%), round único e quedas ao apanhar. Cima e baixo escolhem a linha, esquerda e direita trocam o valor, Enter ou Esc fecha, e tocar na metade esquerda ou direita de um valor o altera no toque. Cada mudança é salva na hora em `ultimate-mugen.cfg` e lida quando a próxima luta começa, atualizando o anel do relógio e as barras de vida; o chip mostra um resumo compacto `99s·2R·100%`. Quando `[rules]` do `tweaks.toml` sobrescreve um valor, o chip ganha um asterisco e a janela avisa que o arquivo está no controle. A janela cabe acima do rodapé e fica longe das notas, do cartão do lutador, dos chips e da grade.

### Comandos antes da luta

Aperte `L` ou clique no chip COMANDOS ao lado de COMPARAR CARTAS para abrir a carta de comandos em estilo quadrinho do lutador sob o cursor, sem começar uma luta. Ela lista os golpes físicos e de energia em duas seções, com os glifos atuais de teclado, controle ou toque do jogador (`ui.input_icons`), o selo de custo de barra e a linha de quadros de início/ativo/recuperação/total. Cima e baixo, a roda do mouse ou um clique/toque escolhem o golpe; o lado direito anima a prévia do golpe destacado e usa o retrato em cache enquanto a prévia carrega. `L`, `Esc` ou o chip X fecham a carta; `Enter` leva o cursor da seleção até o lutador mostrado. Lutadores sem lista de golpes mostram a linha localizada "Nenhuma lista de golpes disponível" e mantêm o chip utilizável. A tela fica em `src/app/select_commands.rs`, `src/app/select_commands/card.rs` e `src/app/select_commands/preview.rs`; nenhuma simulação, replay, configuração ou formato de save muda.

## Elencos grandes (1000+ lutadores e cenários)

- A lista visível (filtro, busca e ordenação) é calculada uma vez e reaproveitada até mudar o filtro, a ordenação, o texto da busca ou o conjunto jogável (`src/app/select_view.rs`). Com 1017 lutadores, ordenar por nome custa cerca de 0,9 ms ao recalcular e 0,08 ms ao reaproveitar.
- A grade usa só as linhas que cabem acima do rodapé, ou acima dos espaços do time nos modos de equipe, então os espaços nunca cobrem a última linha (`src/app/select_grid.rs`).
- O selo do cursor (P1, P2, CPU) fica dentro do tile e não cobre mais o nome do tile de cima. Os nomes são cortados na largura do tile com reticências (`App::fit_label`).
- Uma pílula de busca abaixo do título mostra a busca atual e o número de resultados; `/` ou um clique abre a página de busca, `Esc` ou um clique limpa. A busca procura nome, id, autor, série e perfil, ignora acentos, maiúsculas e hífens, e exige que cada palavra digitada combine (`src/data/search_text.rs`). Nomes que começam com a busca vêm primeiro (depois nomes com a busca, id, autor, série e acertos só de perfil), e o pacote ou repositório de origem do lutador não conta. Cada resultado mostra o rosto, o crédito e as notas, e a contagem usa o escopo dos filtros atuais. Na página de busca, as setas e `PgUp`/`PgDn` escolhem um resultado e `Enter` leva o cursor até ele; uma busca sem resultados continua aberta na mensagem vermelha `Nenhum lutador encontrado`. A grade mostra o mesmo estado vazio com o botão `Limpar busca`, em vez de voltar para a lista inteira quando a busca não encontra nada no filtro ativo.
- O rodapé mostra a página (`pág 3/15`) ao lado da posição.
- `F` ou o botão de estrela marca o lutador sob o cursor como favorito; favoritos ganham uma estrela dourada no tile e são salvos (`favorites.txt`). Cada escolha entra nas 24 escolhas recentes (`recent.txt`). Os chips FAVORITOS e RECENTES mostram só esses lutadores, os recentes do mais novo ao mais antigo (`src/app/select_marks.rs`).
- O chip de autor (`U`, `Shift+U` ou clique) percorre os autores ordenados pelo número de lutadores e se combina com os outros filtros (`src/app/select_author.rs`).
- Em telas de toque a página de busca mostra um teclado na tela (letras, números, espaço, apagar, OK, fechar) e menos linhas de resultado; tocar num resultado o escolhe (`src/app/select_search/keyboard.rs`). `UME_OSK=1` força o teclado no desktop.

## Seleção de cenário

- O Arcade pula a grade por completo e escolhe o primeiro cenário automaticamente com a mesma rotação da escada; Versus, Treino, Sobrevivência, Equipes e os outros modos mantêm a grade.
- Chips de filtro (Todos, Originais, M.U.G.E.N, Favoritos, Recentes), alternados com `Tab`, e caixa de busca aberta com `/` ou um clique; `Esc` limpa a busca.
- `F` ou o botão de favorito marca o cenário selecionado como favorito; favoritos ganham uma estrela dourada no tile e ficam salvos em `stage_favorites.txt`. Confirmar uma luta grava o cenário escolhido entre os 16 mais recentes (`stage_recent.txt`); os chips FAVORITOS e RECENTES mostram só esses cenários, os recentes do mais novo ao mais antigo (`src/app/stage_select/marks.rs`).
- Nomes cortados na largura do tile com reticências; `Home`/`End` vão para as pontas; o rodapé mostra posição e página.
- `Aleatório` sorteia entre os cenários que passam no filtro e na busca atuais.
- As prévias de cenários M.U.G.E.N só começam depois que o cursor para por 0,12 s, uma por quadro, e prévias a mais de seis linhas de distância são liberadas, então rolar por centenas de cenários M.U.G.E.N não mantém todos decodificados na memória.

## Modo de estresse

`UME_STRESS=<n>` (desktop) ou `?stress=<n>` (web) adiciona `n` lutadores e `n` cenários gerados (até 5000), reaproveitando o conteúdo embutido com nomes, autores e séries gerados. É só um gancho de teste. `UME_STRESS=1000 UME_SHOTS_ONLY=roster ultimate-mugen --shots <dir> --res 1280x720 --mute` imprime linhas `roster-perf:` (custo da lista por ordenação, tempo de CPU por quadro andando na grade e na lista de cenários, memória) e salva screenshots da grade, da busca e dos filtros de cenário.
