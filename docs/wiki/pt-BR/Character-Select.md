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

## Força, vida e ordenação

Cada cartão tem uma barra dourada fina na borda inferior, que mostra a força. O painel lateral mostra três medidores acima da placa de nome: FOR (força), VID (vida) e VEL (velocidade de caminhada). Força = ataque × vida / 1000; vida e velocidade vêm dos dados do personagem, nativo ou M.U.G.E.N, e a velocidade é levada para uma tela de 320 de largura, então um lutador HD com o mesmo passo mostra o mesmo número. A tecla `O` alterna a ordem: elenco, força, vida, velocidade e nome. Detalhes em [Character-Select](../Character-Select.md).

## Elencos grandes (1000+ lutadores e cenários)

- A lista visível (filtro, busca e ordenação) é calculada uma vez e reaproveitada até mudar o filtro, a ordenação, o texto da busca ou o conjunto jogável (`src/app/select_view.rs`). Com 1017 lutadores, ordenar por nome custa cerca de 0,9 ms ao recalcular e 0,08 ms ao reaproveitar.
- A grade usa só as linhas que cabem acima do rodapé, ou acima dos espaços do time nos modos de equipe, então os espaços nunca cobrem a última linha (`src/app/select_grid.rs`).
- O selo do cursor (P1, P2, CPU) fica dentro do tile e não cobre mais o nome do tile de cima. Os nomes são cortados na largura do tile com reticências (`App::fit_label`).
- Uma pílula de busca abaixo do título mostra a busca atual e o número de resultados; `/` ou um clique abre a página de busca, `Esc` ou um clique limpa. A busca procura nome, id, autor, série e perfil, ignora acentos, maiúsculas e hífens, e exige que cada palavra digitada combine (`src/data/search_text.rs`). Nomes que começam com a busca vêm primeiro, e o pacote ou repositório de origem do lutador não conta. Cada resultado mostra o rosto, o crédito e os três atributos. Na página de busca, as setas e `PgUp`/`PgDn` escolhem um resultado e `Enter` leva o cursor até ele.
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
