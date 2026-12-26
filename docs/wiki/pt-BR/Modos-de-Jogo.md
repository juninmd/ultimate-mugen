# Modos de jogo

[English](../Game-Modes.md) · **Português (BR)**

O menu principal são duas colunas de blocos: Cima e Baixo percorrem a lista inteira, Direita e Esquerda trocam de coluna. Nos modos de luta da primeira coluna, Esquerda alterna a dificuldade da CPU de 1 a 8.

O menu principal oferece lutas individuais (Arcade, Versus CPU, 2 Jogadores, Treino, CPU vs CPU) e três modos de equipe. A seleção tem um chip de modo (`<` `>` ou `M`) que alterna Versus CPU, 2 Jogadores, CPU vs CPU e os modos de equipe; em modo de equipe, um chip de tamanho (`-` `+` ou `Q` / `E`) define o esquadrão. A versão web permite até 7 por lado; Android e iOS nativos limitam a 5 porque o atlas de sprites é 2048.

| Modo | Lutadores em campo | O round acaba quando |
|---|---|---|
| Equipe · Sequência | 1 por lado, o próximo entra após um KO; o vencedor mantém a vida | um lado fica sem lutadores |
| Equipe · Paralelo | a equipe inteira ao mesmo tempo (2 a 7), cada time começa no seu lado da tela, líder na frente e o resto em pontos aleatórios atrás dele (com semente, então replays batem); `Tab` passa o controle ao próximo | todos os membros de um lado caem |
| Equipe · Tag | 1 ativo + os demais em espera (2 ou 3 por lado) | todos os membros de um lado caem |

Com mais de dois lutadores na tela, cada um leva a cor do seu lado (`p1_tint` / `p2_tint` em `[hud]`, ou azul/laranja com `colorblind`): um anel no chão sob os pés, que fica no chão durante o pulo, um ▼ e uma barrinha de vida sobre a cabeça, e a etiqueta `P1` / `P2` sobre o lutador que cada jogador controla.

## Arcade / Modo História

`Arcade` no menu principal executa a campanha narrativa do Torneio do Eclipse Escarlate com cutscenes completas, progressão dinâmica de vilões e desbloqueio de lutador secreto:

- **Prólogo (`Cutscene kind: 0`).** Cada um dos 15 lutadores nativos possui sua própria introdução narrativa e juramento pessoal antes de iniciar a escada do torneio.
- **Rotação Dinâmica de Vilões Principais.** O topo da escalada de 8 oponentes culmina em um confronto com cutscene pré-luta personalizada e uma arena que só existe ali:
  - **Tier 0 (Primeira Jornada):** O vilão supremo **Mikazuki Oboro** (`oboro`) no **Salão do Eclipse**, que muda a cada fase: lua rubra, sol negro e vazio primordial.
  - **Tier 1 (Após Derrotar Oboro):** **Garan, o Oni das Cinzas** (`garan`) torna-se o novo vilão principal no **Portão das Cinzas**.
  - **Tier 2 (Após Derrotar Garan):** **Valdric Morn** (`valdric`) assume o trono como o tirano imperial final no **Trono da Estrela Rubra**.
  - **Zeradas Seguintes:** Alterna ciclicamente entre os 3 vilões principais. Se o jogador escolher o próprio chefe da rodada, a engine seleciona outro vilão para evitar luta espelho no chefe final.
- **Poderes de Chefe e Fases de Oboro.** Ao assumirem o posto de chefe final do modo história, os vilões recebem atributos de chefe (`boss = true`, 2000 HP, 125% de ataque, IA agressiva de chefe, recarga contínua de super barra, aura visual e banner `CHEFE FINAL`). Ao enfrentar Oboro:
  - **Fase 1:** Oboro utiliza voo, teletransporte sombrio, super velocidade e sua primeira forma (**Véu Desperto**, `form = 1`). Quando derrotado ao menos uma vez em um round, Oboro rompe seu selo no início do round seguinte (`Match::awaken_defeated_boss`).
  - **Fase 2 (Despertar: Eclipse Absoluto - `Cutscene kind: 3`):** Derrotar Oboro pela primeira vez dispara a cutscene **Despertar: Eclipse Absoluto** (`kind: 3`) e inicia a Fase 2 (`Match::awaken_boss_phase(2)`), na qual Oboro luta em **Eclipse Absoluto** (`form = 2`) com vida máxima ampliada (`1.15x`), regeneração contínua de vida, ganho acelerado de barra, IA nível 8 e golpes exclusivos (*Corte do Eclipse Carmesim*, *Chama do Eclipse Eterno* e *Julgamento do Eclipse Absoluto*).
  - **Fase 3 (Cutscene de Duelo Clímax - `Cutscene kind: 4` e Despertar Supremo):** Ao vencer a Fase 2, uma cutscene de combate acelerado com animações reais de golpes, faíscas de armas, linhas de velocidade e impactos retrata o herói e Oboro lutando em velocidade supersônica, culminando na ascensão cósmica de Oboro à forma suprema: **Eclipse Primordial** (`form = 3`). Na Fase 3 ele possui vida aumentada para 1.30x, dano 1.62x, defesa 1.48x, aura ciano/supernova e golpes exclusivos (*Colapso Primordial*, *Supernova do Eclipse Primordial*).
  - **Cutscene do Golpe Decisivo (`Cutscene kind: 5`) e Alvorada Triunfante:** Todo chefe final tem uma cutscene de derrota. Ao derrotar a forma suprema de Oboro, uma cutscene épica de finalização mostra o herói disparando em velocidade estelar para desferir o golpe decisivo, quebrando a katana lendária de Oboro e estilhaçando a lua negra em raios dourados de alvorada.
- **Escolha do chefe final (`Cutscene kind: 9`).** Depois de escolher o lutador, uma tela mostra cada chefe final na arena dele, com o número de fases. Esq/Dir ou um toque percorrem os chefes, Enter/A ou o botão confirma, Esc/B volta aos lutadores. O cursor começa no vilão da rotação (marcado `VILÃO ATUAL`), então confirmar direto mantém a ordem clássica. A escolha vale para a jornada inteira e as revanches. O seu lutador e o parceiro do cooperativo nunca aparecem na lista; qualquer outro lutador com `"boss": true` entra nela. A tela é pulada quando há menos de dois chefes instalados ou quando o lutador tem um arquivo de rota próprio. Código: `src/app/arcade/boss_choice.rs`, `src/app/cutscene/boss_pick.rs`; a faixa de rostos é a mesma da tela do ajudante (`pick_strip.rs`).
- **Rounds.** Cada oponente da escalada cai em um round só. Apenas o chefe final segue a opção *Rounds para vencer*, com no mínimo duas vitórias, então sempre existe um round 2. A partir do round 2 o chefe fica **furioso**: 25% mais ataque, 25% mais defesa, barra de poder cheia, aura e um aviso na tela, não importa quem venceu o round 1. As três fases de Oboro são três lutas, cada uma com seus rounds. Código: `App::arcade_rules` em `src/app/arcade/finale.rs`, `crates/engine/src/matchs/fury.rs`; os replays guardam a regra (`final_boss`).
- **Ajudante opcional da CPU (`Cutscene kind: 8` e `7`).** Depois da cutscene pré-chefe, e só ali, uma tela pergunta quem luta ao seu lado. Esq/Dir percorrem o elenco, Enter/A ou um toque confirma, Esc/B ou a primeira casa segue sem ajuda. O ajudante é um parceiro da CPU (2 contra 1, ou 3 contra 1 no cooperativo) em todas as fases e revanches daquela jornada, ganha uma cutscene de chegada e é citado no final. Código: `src/app/arcade/ally.rs`, `src/app/cutscene/ally_pick.rs`.
- **Cutscenes dirigidas.** Cada cena do arcade é um `Shot` (`src/app/cutscene/direction.rs`, `scenes.rs`): um ângulo de câmera, um movimento de câmera, os atores com pose e trajeto, e um efeito. `stagecraft.rs` encena com os sprites dos lutadores, `plates.rs` carrega a arte e `titles.rs` escreve os letreiros. *Reduzir movimento* congela a câmera e os tremores.
- **Cutscene Final por Personagem (`Cutscene kind: 2`) e Desbloqueio de Oboro.** Ao derrotar o chefe final, cada personagem exibe sua própria cutscene de encerramento em 5 páginas (`src/app/cutscene/endings.rs`). Ao concluir, **Mikazuki Oboro** é desbloqueado na seleção de personagens, a rotação de vilões é avançada e o jogo retorna diretamente à tela de seleção de personagens com anúncio em banner comemorativo e o novo chefe habilitado.

## História (fases de pancadaria)

`História` no menu principal é uma campanha estilo Final Fight / Sengoku: cinco fases, cada uma com algumas **ondas de capangas lutando ao mesmo tempo** (1 contra 2 a 4, usando as regras de equipe simultânea) e fechada por um **chefe de fase**.

- **Salvamento por fase.** Concluir uma fase salva a próxima fase, o lutador, a paleta, a vida, a pontuação e os créditos em um checkpoint local. Volte a História e selecione **Retomar** para iniciar dessa fase ou **Nova campanha** para escolher um lutador. Uma nova campanha substitui esse checkpoint ao concluir uma fase. Terminar a campanha limpa o checkpoint. O progresso fica em `story-checkpoint.json` ao lado do executável ou no armazenamento do navegador.
- **Estrutura e avanço para a direita.** Fase = 4 ondas + 1 chefe ao longo de um cenário estendido (`assets/stages/story/<arena>.png`). Conforme cada onda de capangas é derrotada, o protagonista avança para a direita para a próxima parte do cenário enquanto a câmera acompanha suavemente (`Match::lane_scroll_step`, `App::story_advance_in_place`), até chegar ao final do cenário onde aguarda o **chefe de fase**. Cenários: Becos da Cidade (praça), Metrô (Neo-Metrópole), Bambuzal, Área Industrial (Cratera Vulcânica) e Cobertura do Chefão (Dojo). Chefes: Bruno, Marlow, Lian, Garan, Valdric. Se você escolher um chefe como lutador, entra o substituto (Daichi, Kaname, Shion, Haruki, Kaito).
- **Cenário animado em loop.** O fundo da fase é animado em todos os segmentos. Com os 16 quadros do loop ambiente do cenário carregados, o renderizador remonta a faixa a partir do quadro atual a cada desenho: o primeiro segmento é a arena, os três do meio são cadeias espelhadas de uma janela da arena e o segmento do chefe é a arena invertida. A gradação de cor segue a mesma rampa da faixa estática e as emendas de 70 px recebem um crossfade com fatias espelhadas (um teste compara as duas versões pixel a pixel fora das emendas). O loop avança a cada quatro ticks, com o mesmo ciclo de 64 ticks do modo versus, e não consome textura extra. O layout fica em `src/stage/stages/story_loop.rs` e o desenho em `src/render/story_loop.rs`; a faixa estática continua como reserva. Evidências em `screenshots/story-loop/`, geradas com `UME_TOUR=storyloop` (e `UME_TOUR_BURST=1` para os GIFs).
- **Vida dos vilões e chefes.** Os capangas das ondas têm cerca de 10 % da vida máxima do protagonista (`9 %` a `12 %` via `villain_life_ratio` em `src/modes/story/stages.rs`); já os chefes ao final da fase têm 150 % de vida e 110 % de ataque.
- **Vida acumulada.** A barra que você termina uma onda é a que começa a próxima, mais 20 % após a onda e 60 % após a fase (as "comidas" dos arcades originais).
- **Quebráveis, comida e fases bônus.** Toda luta tem caixotes ou barris que quebram ao serem golpeados e podem soltar comida (maçã +12 %, pizza +25 %, assado +50 % de vida), uma gema (pontos) ou uma bateria (energia). Depois dos chefes das fases 1 e 3 começa uma fase bônus no mesmo lugar: destrua o carro ou quebre todo o estoque antes do tempo acabar. Regras, arquivo de dados e arte: [Objetos de cenário](Objetos-de-Cenario.md).
- **Créditos.** São 3 créditos; ao cair você pode *Continuar* (retoma a mesma luta com 60 % de vida) até acabarem.
- **Pontuação.** `ScoreTotal` do motor mais bônus por onda (500 x fase, chefe x4).
- **Dificuldade.** Nível da CPU sobe por fase e +2 nos chefes (máx. 8).
- **Faixas de profundidade (estilo Final Fight).** O Story tem uma faixa de chão: dois botões extras andam para o fundo ou para a frente do cenário (P1 `Z` / `X`, P2 `Num -` / `Num +`, reconfiguráveis em Controles; os bits do motor são `LANE_UP` / `LANE_DOWN`). Só anda no chão e com controle, e cada fase limita a faixa ao chão real (`lane_far` / `lane_near` em `src/modes/story/stages.rs`). O golpe só acerta, e os corpos só se empurram, quando os dois estão a até 14 unidades de profundidade; a CPU se alinha ao herói sozinha. Sprites, sombras, reflexos e efeitos acompanham a faixa e quem está mais perto desenha na frente. Os outros modos nunca ativam as faixas.
- **Botão de defesa.** O Story tem um botão exclusivo de defesa (P1 `C`, P2 `Num *`, reconfigurável). Enquanto segurado, quem está no chão e com controle bloqueia como se segurasse para trás, sem recuar (com Baixo, defende agachado). Fora do Story é ignorado.
- **HUD do Story.** Capangas não têm barra de vida nem ficha de equipe. O herói mantém o painel da esquerda, uma faixa inferior mostra fase, onda, pontos e créditos, e a luta de chefe ganha uma barra larga de **Vilão da Fase** (nome e vida) à direita.
- **Chefe final e epílogos.** O chefe final é **Valdric Morn**, comandante do Império da Estrela Rubra e chefão por trás da gangue, na Cobertura do Chefão; quem joga com Valdric enfrenta **Kaito Arashi**. Ao vencê-lo, cada lutador do elenco tem o seu próprio epílogo em cutscene, em português, inglês e espanhol, com cinco páginas: o chefe caído fala com o lutador na cobertura à noite, o lutador responde em pose de vitória, duas páginas de narração no cenário de origem do lutador (amanhecer e depois dia claro) e o cartão `FIM` com o nome do lutador e o título do epílogo. O cenário é a ilustração de um cenário existente, com panorâmica lenta, partículas de luz, faixas de cinema, fade na troca de cena e texto digitado letra a letra. `OK` revela a fala e depois avança, `ESC` pula para o cartão final. Os textos ficam em `assets/story/epilogues.json`, por id de lutador (`scene`, `title`, `boss`, `reply`, `pages`); lutadores sem entrada, como os personagens M.U.G.E.N importados, ganham um epílogo inventado: um dos modelos `*:tale1` a `*:tale6`, escolhido por um hash estável do id, com `{name}` trocado pelo nome do lutador (a chave `*` fica como último recurso). O lutador usa as próprias animações na cena: caminhada ao chegar em casa, provocação ou pose de vitória ao responder, e pose de vitória no fim (`src/modes/story/epilogue_pose.rs`). Para trocar ou criar epílogos sem recompilar, salve um arquivo no mesmo formato como `story-epilogues.json` ao lado do executável (ou no armazenamento do navegador): as entradas dele substituem as embutidas lutador por lutador. Evidências em `screenshots/story-epilogues/`, geradas com `UME_TOUR=epilogue`; o teste no navegador é `node scripts/web/epilogue-smoke.js web/dist`.
- **Capangas (`assets/chars/npc_*.json`, gerados por `ume-tools gen-story-npcs`).** Lutadores com sprites próprios em `assets/chars/sprites/npc_*/`, ocultos na seleção (`"npc": true`), escalados no Modo História para ~10 % da vida do protagonista, cada um com uma habilidade própria: Brute (11 % da vida do herói, golpes fortes com armadura), Razor (9 % da vida, 35 % mais rápido, chutes avançam), Spitfire (10 % da vida, jab lança orbe), Colossus (12 % da vida, armadura em todo golpe básico), Phantom (9 % da vida, rápido e invulnerável ao chutar). Os golpes usam lutadores jogáveis como base mecânica.Sua arte é só de sprites PNG: troque os arquivos em `assets/chars/sprites/npc_*/` e refaça os packs web com `ume-tools pack-sprites`.

Captura de evidências: `UME_TOUR=storymode ultimate-mugen --shots <dir> --res 1280x720 --mute`.
## Sobrevivência

`Sobrevivência` no menu principal é uma sequência sem fim contra o elenco inteiro:

- **Oponentes.** Depois de escolher seu lutador, o jogo sorteia o adversário a cada rodada (nunca o chefe oculto, nunca um pacote quebrado). O cenário gira a cada rodada.
- **Escalada.** O nível da CPU sobe a cada duas lutas, partindo da sua dificuldade e com teto 8.
- **A vida continua.** A barra com que você termina uma luta é a mesma com que começa a próxima, mais a recuperação configurada em Jogabilidade › *Vida recuperada (Sobrevivência)* (0 / 20 / 35 / 50 / 100 %). Um KO encerra a sequência.
- **Pontuação.** Cada vitória soma o `Score`/`ScoreTotal` da engine para o seu lado mais um bônus de `1000 × rodada`, então o número é determinístico e vem da própria simulação.
- **Fim de jogo.** A tela final mostra a pontuação, quantas lutas você venceu e o recorde local; o recorde fica salvo em `ultimate-mugen.cfg` (`survival_best`) e um novo recorde é destacado.
- **Replays.** A última luta é arquivada como qualquer outra e pode ser assistida pela tela de fim de jogo (botão R) ou pelo navegador de Replays; o replay guarda a vida inicial para a re-simulação bater exatamente.

Estatísticas de pontuação usadas: `Fighter::score` e `Fighter::score_total`, preenchidas por `HitDef.score` e pelos controladores `ScoreAdd`/`TargetScoreAdd` e lidas pelos triggers `Score`/`ScoreTotal`.

## Cooperativo de 2 jogadores (Arcade e Sobrevivência)

Aperte `V` na tela de seleção (ou clique no botão **CO-OP 2P**) para começar Arcade ou Sobrevivência com dois
jogadores humanos **no mesmo lado**:

- P1 e P2 escolhem um lutador cada; os dois ficam em campo juntos (2 contra 1) usando o suporte a equipe simultânea
  da engine, então pushboxes, mira e câmera normais valem.
- O lado só perde o round/sequência quando **os dois** lutadores caem (regra de KO `team_simul`).
- As entradas são independentes: P1 usa as teclas/controle do jogador 1, P2 as do jogador 2 (sem precisar de `Tab`).
  O HUD marca cada lutador como `P1` / `P2` pelo slot do piloto, não pelo lado.
- O Arcade mantém os dois lutadores pela escada e troca o oponente a cada rodada; a Sobrevivência faz o mesmo a cada onda.
- Replays gravam os dois slots, então uma luta cooperativa se repete exatamente.

Chaves da engine: `Match::team_simul`. Os slots entram intercalados (`P1`, oponente, `P2`), então `roots()[0]` e
`roots()[2]` são o par humano.

## Equipe Tag

Cada lado tem 2 ou 3 lutadores. No início de todo round só o primeiro está em campo; os outros esperam.

- **Troca.** Aperte o botão Tag (`R` no P1, Num Enter no P2; configurável em Controles, ação "Troca (Tag)"). Em controle e toque a troca usa o botão de despertar (R3 / SELECT), porque o despertar fica desativado neste modo. A CPU troca sozinha quando o lutador está abaixo de 30 % de vida e o parceiro está bem mais saudável.
- **Recarga.** Depois de cada troca o lado espera `tag_cooldown_max` ticks (padrão 180, três segundos). O HUD mostra uma barra e a marca `TAG` sob o retrato de cada parceiro.
- **Janela de tag cancel.** A troca só é aceita quando o lutador ativo tem controle, ou nos primeiros `tag_cancel_window` ticks (padrão 30) depois de um golpe seu tocar o oponente (acerto ou bloqueio). Dá para cancelar a recuperação de um golpe que conectou no parceiro, mas não no meio de um golpe no ar nem enquanto se apanha.
- **Lutadores em espera.** Ficam invisíveis, não podem ser acertados, empurrados nem alvejados (`enemy`, `P2`, `EnemyNear` os ignoram), não recebem entrada e mantêm a vida. Seguem a posição do lutador ativo, então entram exatamente onde a troca ocorreu, no estado 0 e com controle.
- **KO.** Quando o ativo morre, o próximo parceiro vivo entra sozinho após 50 ticks (a recarga é ignorada). O round só acaba quando todos os membros de um lado ficam sem vida; o tempo esgotado decide pela soma da vida da equipe.
- **Vida e variáveis** de quem saiu ficam intactas; todos começam o round seguinte com vida cheia.
- **Scripts.** `TeamMode` retorna `3` neste modo. `TagOut` / `TagIn` trocam os lutadores de verdade (veja [Extensões Ikemen](../Ikemen-Extensions.md)); `Standby` vale `1` para quem espera e `NumPartner` conta os parceiros.
- **Replays** gravam o botão Tag como qualquer entrada, então uma luta Tag se repete exatamente.

Chaves da engine (`Match`): `team_tag`, `tag_cooldown_max`, `tag_cancel_window`. Evento: `Event::Tag { side, fighter }`.

## Lutas maiores que 1 contra 1

Toda luta com mais de dois lutadores, e toda luta da Arena do Poder ou do Modo Chefe de qualquer tamanho (`Match::crowded`: equipe simultânea e tag, cooperativo, ondas do modo história, Arena do Poder), perde as paradas cinematográficas para o resto do campo continuar lutando:

- A transformação (`T`) mantém o clarão, a aura e a proteção de quem se transforma, mas o congelamento de um segundo só acontece no 1 contra 1 comum (`Match::awakening_flare`).
- `SuperPause` ainda gasta energia, toca o efeito e o som e emite `Event::Super`, mas não congela a luta, não escurece a tela e não dá `unhittable`; `Pause`, `SlowMo`, a câmera lenta de `Cinema`, a câmera lenta do rush cancel e os pedidos de `Zoom` / `Camera` são ignorados.
- A faixa SUPER ART, o flash de tela, o desfoque radial e o foco de arremesso só aparecem no super de um lutador humano; super da CPU fica só com o efeito local.
- A câmera sempre enquadra os lutadores controlados por humanos. Cada vaga humana envia `k::PILOT` junto com o input, o motor guarda em `Fighter::piloted` e remove o bit antes do buffer de comandos, então o replay reproduz a mesma câmera.
- Na Arena do Poder a borda da plataforma conta como borda de tela para `FrontEdgeBodyDist` / `BackEdgeBodyDist`, então estados MUGEN de bater na parede quicam ali em vez de perseguir uma borda que se afasta; um lutador em estado de golpe que passa 120 px da borda sai da arena (ring out), e a câmera nunca abre mais que 1,25 × `zoom_max`.

## Boneco de treino

No Treino, o menu de pausa (aba Jogo) tem a linha **Comportamento do boneco**. Confirmar alterna o plano, que vale na hora e é mantido ao reiniciar a luta:

| Plano | O que o boneco segura |
|---|---|
| Parado | Nada |
| Agachado | Baixo |
| Pulando | Cima a cada aterrissagem |
| Defendendo | Trás, só enquanto o rival ataca ou há projétil vivo (ele não sai andando) |
| Defesa baixa | Baixo, mais trás enquanto ameaçado |
| Gravar meus comandos | Nada; tudo que você aperta é gravado (até 10 s) |
| Reproduzir gravação | Seus comandos gravados em loop, espelhados para o lado do boneco |
| IA aprende você | Conta como você troca de ação (andar, agachar, pular, atacar) e responde à ação mais provável: defesa para trás se você vai atacar; ataque ao pular, andar ou agachar. Não zera ao trocar de plano |

O plano fica em `Pilot::Dummy(DummyPlan)` (`src/session/dummy.rs`); o boneco aperta bits reais de entrada, então regras de defesa, empurrão e dano de chip são os da própria engine. A gravação fica em `src/session/dummy_tape.rs`. O painel à direita (`src/fight/hud/training_panel.rs`) mostra sempre o plano atual do boneco no Treino e acrescenta o tamanho da fita quando existe. Capturas: `UME_SHOTS_ONLY=pause` grava `training-dummy-*.png` e `pause-training-dummy.png`; `UME_SHOTS_ONLY=training` grava `training-tape-playback.png`. Evidência: `training-dummy-badge-before.png`, `training-dummy-badge-after.png`, `training-dummy-badge-panel.png`.

## Reiniciar posições no Treino

Aperte **Backspace** durante uma luta no Treino, ou escolha **Reiniciar posições** no menu de pausa (aba Jogo, também disponível para toque e controle), para trazer os dois lutadores de volta aos pontos iniciais no centro com vida e barra de poder cheias e estado neutro. Projéteis, explods, textos de combate, pausas e transformações ativas são limpos, contadores de combo zeram e a câmera volta ao início; o plano do boneco e o melhor combo permanecem. A ação fica em `Match::training_reset` (`crates/engine/src/matchs/round_reset.rs`) e é ligada ao atalho Backspace em `src/app/fight_screen.rs` e à ação de pausa em `src/app/pause.rs`. Fora do Treino não faz nada. Evidência: `UME_SHOTS_ONLY=training` grava `training-reset-before.png`, `training-reset-after.png` e `pause-training-reset.png`; testes em `crates/engine/tests/training_mode.rs`.

## Estatísticas de combo no Treino

No Treino, o cartão abaixo do painel de dados de quadro mostra o dano do combo atual e o maior combo da sessão: **COMBO ATUAL** conta acertos e dano enquanto o combo está ativo, e **MAIOR COMBO** guarda a maior contagem de acertos da sessão, usando o maior dano para desempatar. O estado puro fica em `src/fight/hud/training_stats.rs`; o cartão é desenhado por `src/fight/hud/training_stats_panel.rs` e reiniciar posições mantém o maior combo da sessão. O menu de pausa (aba Sistema) tem **Zerar estatísticas do treino** para limpar o combo atual e o maior combo de uma vez, com aviso no rodapé. Evidência: `UME_SHOTS_ONLY=training` grava `training-stats-best.png`, `training-stats-current.png`, `pause-training-stats.png`, `pause-training-stats-reset.png` e `training-stats-reset.png`; a comparação antes/depois é `training-combo-stats-before.png` e `training-combo-stats-after.png`, e `training-combo-stats-tests.png` mostra os testes passando.

## Histórico de inputs opcional no Treino

O cartão compacto **COMANDOS** à esquerda do HUD do Treino mostra os últimos 14 inputs humanos com a seta de direção, a notação numérica, os botões e os quadros segurados. Dá para esconder ou mostrar na aba Sistema do menu de pausa, na linha **Histórico de inputs**, inclusive durante a luta; a escolha fica salva como `input_history` em `ultimate-mugen.cfg`, permanece entre reinícios e só vale no Treino. Escondido, o contador de combo volta à margem esquerda normal. Evidência: `UME_SHOTS_ONLY=training` grava `training-input-history-on.png`, `training-input-history-off.png`, `pause-training-input-history-off.png` e `pause-training-input-history-on.png`.

## Vida e barra infinitas no Treino

O menu de pausa do Treino (aba Jogo) tem a linha **Vida e barra infinitas**. Quando ligada, os dois lutadores (sem contar ajudantes) recuperam vida e barra de poder cheias a cada quadro, permitindo praticar combos, supers e transformações sem parar para reiniciar. O painel do HUD do treino mostra **INFINITO** enquanto está ativo e a linha da pausa mostra **ON**; a opção permanece ao reiniciar a luta dentro do Treino e nunca se aplica fora dele. A recarga pura fica em `src/session/training_refill.rs` e é chamada por `Session::step` apenas em lutas de treino. Evidência: `UME_SHOTS_ONLY=training` grava `training-infinite-before.png`, `training-infinite-after.png` e `pause-training-infinite.png`.

## Avançar um quadro no Treino

Com a luta pausada no Treino, aperte **`.`** (ou escolha **Avançar um quadro** no menu de pausa, aba Jogo, que também funciona no toque e no controle) para avançar a luta congelada em exatamente um tick de 60 Hz. O menu de pausa continua aberto, a linha mostra o quadro atual (`F n`) e um aviso curto confirma o novo número do quadro; use para inspecionar startup, ativo e recuperação tick a tick. O atalho fica desligado em replays e enquanto um diálogo de confirmação está aberto. Ele reutiliza `Session::step_frame` (`src/session.rs`), com a regra do Treino em `src/app/fight_screen/training_step.rs`; a ação de pausa fica em `src/app/pause.rs` e `src/app/pause/state.rs`. Evidência: `UME_SHOTS_ONLY=training` grava `pause-training-frame-step.png` e `training-frame-step-advanced.png`.

## Dados de quadro na lista de golpes

A aba **GOLPES** do menu de pausa mostra os dados de quadro de cada golpe no cabeçalho do cartão de prévia: startup, ativo, recuperação e total em ticks (`S n · A n · R n · T n`), ou só `T n` em animações sem hitbox. A contagem vem das caixas Clsn1 da animação de prévia do golpe, com a mesma convenção do painel de dados de quadro do Treino (`training_data::analyze`). Vale para lutadores nativos e M.U.G.E.N importados e atualiza ao percorrer a lista. Evidência: `UME_SHOTS_ONLY=pause` grava `pause-moves-frame-data.png`.

## Confirmar antes de sair da luta

Sair da luta pelo menu de pausa pede confirmação antes, para que uma tecla ou toque sem querer não encerre a partida. **Reiniciar luta** (fora do Treino), **Trocar personagens** e **Menu principal** abrem um diálogo que começa em **Cancelar**; `Esq`/`Dir` ou `Cima`/`Baixo` alternam entre Cancelar e a ação, `Enter` confirma, `Esc` cancela, e toque ou mouse podem clicar em qualquer botão. No Treino, **Reiniciar luta** continua reiniciando na hora porque só reinicia o treino. O diálogo fica em `src/app/pause/confirm.rs` e as regras puras de transição têm testes unitários. Evidência: `UME_SHOTS_ONLY=pause` grava `pause-confirm-leave.png` e `pause-confirm-leave-selected.png`.

## Arena do Poder

Escolha **Arena do Poder** no menu principal, ajuste a partida e escolha seus lutadores para enfrentar a CPU. A luta acontece no **Reino do Vazio**, um mapa próprio: 29 lajes flutuantes em seis níveis de 64 px a cada 5.540 px, com pelo menos 300 px entre lajes do mesmo nível, então cada subida é um pulo duplo de verdade (80 a 120 px de vão entre uma laje e a próxima acima). Atravesse-as no salto e pouse nelas durante a descida. O lutador ainda pode voltar enquanto estiver acima da base. Ao cair pela borda, ele gira no ar e só é eliminado quando sai da arena. A câmera acompanha a altura e abre o enquadramento quando os lutadores se afastam na horizontal ou na vertical.

Os dois lutadores começam no chão, sob uma plataforma interna do primeiro nível, então uma caminhada e um salto chegam nela. Até o rival pousar numa plataforma, ou até um golpe acertar, a CPU sobe para a própria plataforma e não ataca. Depois desse primeiro pouso a CPU luta com a pressão de sempre, e o ring-out continua encerrando o round.

### Controles: escolha o lado, defenda de propósito

- **Segure um lado para escolher com quem lutar.** Segurar esquerda ou direita por `SIDE_PICK_TICKS` (9 quadros) vira seu lutador para o inimigo mais próximo daquele lado e trava a mira nele: a direção, os golpes que perseguem e o duelo 1 contra 1 seguem esse inimigo até ele cair, ficar a mais de 640 px ou você segurar o outro lado. Um passo curto para trás mantém a direção, e sem ninguém daquele lado nada muda. Código: `crates/engine/src/matchs/side_pick.rs` (`Fighter::aim`).
- **Recuar nunca defende.** Uma pessoa defende com a tecla **Defender** (`C` no jogador 1, `*` do teclado numérico no jogador 2, dá para trocar) ou segurando **baixo + trás**, que funciona no teclado, no controle e no toque. A CPU e seus parceiros da CPU defendem como antes. Código: `Match::wants_guard` em `crates/engine/src/matchs/guard.rs`. A tela de ajuste e uma linha no começo da primeira luta na arena explicam isso.

### Time contra enxame (1 a 20 contra até 100)

A entrada do menu abre uma tela de ajuste antes da seleção: **seu time** (1, 2, 3, 4, 5, 10 ou 20 lutadores, até 10 no Android/iOS, todos escolhidos por você), **inimigos** (1, 5, 10, 25, 50 ou 100), quantos deles ficam em campo **ao mesmo tempo** (AUTO, 12, 25, 50 ou 100) e o **tipo** de inimigo (lutadores aleatórios ou um lutador escolhido, repetido). Funciona com mouse, toque, teclado e controle.

- **Ao mesmo tempo** define quantos inimigos dividem o campo. AUTO usa 100 no computador (versão desktop ou navegador), 25 no navegador do celular ou tablet e 12 no Android/iOS; qualquer aparelho pode pedir até 100, e a tela avisa quando isso passa do AUTO dele. Com 100 inimigos a simulação leva cerca de 0,3 ms por quadro e não aloca nada (`tick_alloc.rs`). Quando um cai, outro entra depois de um instante no chão ou em uma plataforma, entre 600 e 1.500 px do seu time (até 3.600 px com 100 em campo), no ponto mais longe de todos os outros lutadores, até o total escolhido acabar. O round termina quando o último inimigo cai ou quando seu time inteiro cai.
- Inimigos aleatórios saem de um limite de lutadores distintos dividido com o seu time (24 no desktop, 16 no navegador, 10 no celular, nunca menos de 3 tipos de inimigo): jogando sozinho no navegador você enfrenta até 15 inimigos diferentes, com time de 5 enfrenta 11. Cópias do mesmo lutador compartilham sprites e são distribuídas por igual no campo, então atlas e memória não crescem com a quantidade de inimigos.
- O mapa cresce com a multidão: usa um número ímpar de blocos da arena original de 1.108 px (1, 3, 5 ou 7) vezes `ARENA_MAP_SCALE` (5), ou seja, de 5 a 35 blocos (5.540 a 38.780 px), repetindo as plataformas. As bordas de queda acompanham o mapa maior. No 1 contra 1 os lutadores começam nos pontos clássicos do meio.
- **Duelos 1 contra 1:** cada lutador do seu time recebe um único inimigo (pares mais próximos primeiro, recalculados a cada frame, `Match::duel_partner` em `crates/engine/src/matchs/duel.rs`). Inimigos sem duelo esperam: a CPU fica entre 480 e 720 px do lutador mais próximo do seu time (cada grupo de oito espera 180 px mais longe, então 100 inimigos formam anéis em vez de uma pilha), recua quando você chega perto e não ataca (`crates/engine/src/ai/arena_wait.rs`). Ir até um inimigo que espera, ou vencer o atual, começa o próximo duelo.
- A câmera segue só o seu time, então inimigos distantes não esticam o zoom. Lutadores fora da tela não são desenhados.
- Um **minimapa** aparece abaixo do HUD sempre que o mapa é mais largo que a tela: pontos verdes e ciano são seu time, vermelhos são os inimigos e a moldura amarela é a câmera. O HUD mostra os inimigos restantes sobre o total.

- **Regra: vida ou queda:** a linha **Regra** da tela de ajuste escolhe como os lutadores saem. **Vida** é a regra clássica: sai quem perde toda a vida ou cai da arena. **Queda** (`Match::enable_ring_out`, `crates/engine/src/matchs/ring_out.rs`) mantém todo lutador com pelo menos 1 de vida, então ninguém sai por dano; em vez disso, cada golpe arremessa mais longe quanto menos vida sobra (`launch_scale`: 1x com vida cheia até 2,5x sem vida), e abaixo de 35% de vida todo golpe joga o lutador para o alto. Só sai quem cai da arena. Arremessos e `LifeAdd` seguem a mesma regra. Evidência: `UME_SHOTS_ONLY=arena-queda ultimate-mugen --shots <dir> --res 1280x720 --mute` acerta o mesmo golpe com vida cheia e com vida baixa perto da borda.
- **Times: 2, 3 ou 4:** a linha **Times** da tela de ajuste divide os inimigos em times rivais (`Match::enable_factions`, `crates/engine/src/matchs/factions.rs`). Seu time é sempre o time 0; com 3 ou 4 times os inimigos são distribuídos em rodízio em 2 ou 3 times rivais que também lutam entre si, e vence o último time de pé. Quem pode acertar, empurrar, defender, trocar golpes e mirar em quem segue `Fighter::faction` (helpers e projéteis herdam o do dono), então a luta clássica de 2 times não muda. Com mais de 2 times a arena deixa de formar duelos e todo mundo luta ao mesmo tempo; cada time tem sua cor sobre a cabeça dos lutadores e no minimapa, e um placar acima do minimapa conta quantos ainda estão de pé em cada time. Escolher 3 ou 4 times sobe o número de inimigos para pelo menos 5. Evidência: `UME_SHOTS_ONLY=arena-times ultimate-mugen --shots <dir> --res 1280x720 --mute` coloca um time de 2 jogadores contra 2 times rivais e mostra quantos golpes acertaram entre os times inimigos.
- **Arte do mapa:** nove PNGs em `assets/stages/void/` desenhados por `src/stage/void_arena.rs`: nebulosa em espiral, sete esferas gigantes com estrelas, arquibancadas flutuantes com público, o pilar central com a chama, colunas quebradas, piso, ponta do piso, laje e pedras à deriva, cada um com seu parallax. Ao longe, duplas de lutadores cruzam o céu como riscos de luz e se chocam. O pilar desce conforme o relógio do round corre. Tudo fica parado com movimento reduzido. A versão web baixa os PNGs quando a tela de ajuste abre; nada fica embutido no wasm. Para gerar de novo: `pip install bpy==5.3.1 pillow` (Python 3.13) e `python tools/void/build.py [peça...]`.
- **Elixir do poder:** um frasco brilhante flutua na plataforma mais alta (marcado em dourado no minimapa). Quem chegar primeiro, seu lutador ou qualquer inimigo, dobra a vida máxima e a preenche por completo. Existe uma vez por round e é devolvido quando o próximo round começa. Código: `crates/engine/src/matchs/elixir.rs`, desenho em `src/power_arena_elixir.rs`.
- **Quem derrubou quem:** na Power Arena e no Modo Chefe uma lista no lado direito mostra as últimas cinco eliminações, cinco segundos cada: "Garan the Ashen Oni derrubou Kaito Arashi", "Kaito Arashi jogou para fora Shion Kurogane", ou "Shion Kurogane caiu da arena" quando ninguém acertou o lutador. O crédito vai para o lutador principal do último golpe (`Fighter::last_hit_by`), os nomes usam a cor de cada time e um lutador que volta pode aparecer de novo. Código: `src/fight/hud/kill_feed.rs`. Evidência: `UME_SHOTS_ONLY=boss UME_BOSS=garan UME_BOSS_SQUAD=10 UME_BOSS_FRAMES=450` grava `boss-fight.png` com a lista.

Código: simulação em `crates/engine/src/matchs/swarm.rs` e `crates/engine/src/matchs/power_arena.rs`, subida inicial em `crates/engine/src/ai/arena.rs`, tela de ajuste em `src/app/arena_setup.rs`, `arena_rows.rs`, `arena_limits.rs` e `arena_pick.rs`, posições das plataformas em `crates/engine/src/matchs/power_platforms.rs`, mapa em `src/stage/void_arena.rs`, minimapa em `src/stage/power_arena.rs`.

Na versão web, abra uma luta diretamente com `?modo=arena&p1=kaito&p2=shion&luta=1`.

## Arena 3D

Qualquer lutador do elenco, 3D ou de sprite, em um ringue redondo com movimento livre e duas câmeras: veja [Arena 3D](Arena-3D.md).

## Modo Boss

Escolha **Modo Boss** no menu principal. Uma equipe de até 20 lutadores (10 no Android/iOS) enfrenta um único chefe no **Santuário do Eclipse**, um mapa que só existe neste modo e nunca aparece na lista de cenários.

- **Mapa:** 5.540 px de largura, com 29 lajes de pedra penduradas por correntes em quatro andares de 52 px; o andar de cima deixa o centro aberto para o eclipse ficar à vista. O layout das plataformas é próprio (`crates/engine/src/matchs/arena_layout.rs`, `Match::arena_layout`): o chão, o teto da câmera e a subida da CPU leem dele, e a Arena do Poder tem o próprio. Quem da equipe cair por uma das pontas está fora; o chefe fica preso ao mapa.
- **Arte do mapa:** sete PNGs em `assets/stages/eclipse/` desenhados por `src/stage/boss_arena.rs`: céu do eclipse, guardiões colossais e ruínas (cada um com seu parallax e sua resposta ao zoom), piso, ponta quebrada do piso, laje (duas pontas de 40 px mais trechos de 80 px, então a largura é 80 + 80n) e corrente. O pulso do eclipse, os olhos dos guardiões, o fogo dos braseiros e as brasas são desenhados ao vivo e ficam parados com movimento reduzido. A versão web baixa os PNGs quando o ajuste do Modo Boss abre; nada vai embutido no wasm. Para gerar de novo: `pip install bpy==5.3.1 pillow` (Python 3.13) e `python tools/eclipse/build.py [peça...]`.
- **Regras do chefe:** 50x vida, 10x força, 2x velocidade (o chefe roda dois passos de estado e física por quadro), energia infinita (sempre cheia). Ele nunca cai: os golpes tiram vida, mas o chefe continua o golpe atual, não congela no impacto, não pode ser agarrado nem malabarizado e nunca entra em estado de hit ou queda. Só o golpe que zera a vida o derruba.
- **Atordoado a cada barra perdida:** sempre que o chefe perde uma das 50 barras de vida ele fica atordoado por 3 segundos (180 ticks): larga o golpe, desce se estava no ar e não consegue agir, enquanto estrelas giram sobre a cabeça e a barra mostra ATORDOADO. Um golpe que tira várias barras causa um único atordoamento, e uma barra perdida durante o atordoamento recomeça os 3 segundos. O código do próprio personagem não consegue sair antes. Código: `crates/engine/src/matchs/boss_stun.rs` (`BOSS_STUN_TICKS`, `Event::BossStun`, estado 19904 da engine), `src/fight/vfx/boss_stun.rs`. Evidência: `UME_BOSS_STUN=1` com `UME_SHOTS_ONLY=boss` grava `boss-stun.png` e `boss-stun-over.png`.
- **Fases do chefe:** com metade da vida o chefe fica **Furioso** (força x1,25 além dos 10x) e com 20% entra na **Forma final** (três passos por quadro em vez de dois). Cada fase acontece uma vez por luta, na ordem, mesmo quando um golpe pula as duas: a tela treme, aparecem uma explosão e um aviso, e a barra do chefe mostra FURIOSO ou FORMA FINAL ao lado do contador. Código: `crates/engine/src/matchs/boss_phase.rs` (`Event::BossPhase`, `Match::boss_phase`), `src/fight/vfx/boss_phase.rs`. Evidência: `UME_BOSS_LIFE=0.45` (ou `0.15`) com `UME_SHOTS_ONLY=boss` ajusta a vida do chefe depois do print inicial e grava `boss-life-45.png`.
- **Ajuste:** escolha o tamanho da equipe (1, 3, 5, 10, 15 ou 20) e o chefe: **do dia** (um lutador aleatório que muda todo dia às 00:00 UTC, igual para todos com o mesmo elenco) ou **escolher** (na seleção, depois da sua equipe). A linha **Você escolhe** diz quantos lutadores da equipe são seus: **todos** (o padrão, a CPU não escolhe ninguém) ou um número menor, e só então a CPU sorteia o resto, sem repetir ninguém enquanto houver lutador novo no elenco.
- **Semente de cura:** no lugar do elixir da Power Arena, uma semente brilhante espera numa laje do alto do mapa (primeiro em x = -1040). Um lutador da equipe que esteja ferido e chegue até ela enche a vida (a barra não aumenta); lutadores com a vida cheia e o chefe não a pegam. Ela nasce de novo 30 segundos depois na outra laje do alto (x = 1040) e depois vai alternando. Código: `crates/engine/src/matchs/boss_bean.rs` (`BEAN_SPOTS`, `BEAN_RESPAWN_TICKS`), desenho em `src/stage/power_arena_elixir.rs`. Evidência: `UME_BOSS_BEAN=1` com `UME_SHOTS_ONLY=boss` grava `boss-bean.png` e `boss-bean-eaten.png`.
- **Memória:** cabem 21 lutadores diferentes em campo. Cópias do mesmo lutador usam a mesma paleta, então compartilham um único conjunto de sprites, e a arte decodificada sem recorte de um lutador é liberada assim que ele é compilado (veja [Desempenho](Desempenho.md)): no navegador, o 20 contra 1 com 16 lutadores diferentes foi de 2.141 MB para 1.148 MB de memória wasm. Os retratos da faixa da equipe no HUD usam miniaturas de 128 px em cache, então 19 retratos não são reenviados inteiros a cada quadro.
- **HUD:** a barra de vida do chefe, no topo direito, é empilhada: cada cor é uma das 50 barras e o contador (`x50`) mostra quantas restam; o round termina quando o chefe ou a equipe inteira cai (relógio de 20 minutos).
- **Recorde do chefe do dia:** uma vitória contra o chefe do dia fica guardada no cartão do jogador (`player-card.json`, `boss_best`) naquele dia. Uma equipe menor vence qualquer equipe maior e, com a mesma equipe, vale a vitória mais rápida; um novo dia ou um novo chefe do dia começa do zero. A tela de preparação mostra o recorde de hoje abaixo das regras e a tela de resultado avisa quando uma vitória bate o recorde. Lutas contra um chefe escolhido não contam. Código: `src/data/player_card/boss_record.rs`. Evidência: `UME_BOSS_RECORD=1` com `UME_SHOTS_ONLY=boss` grava `boss-results-record.png` e `boss-setup-record.png` a partir de uma vitória de exemplo (equipe de 5, 151 s).

Na versão web, abra uma luta diretamente com `?modo=boss&p1=kaito&p2=garan&luta=1&time=20` (`p2` é o chefe, `time` o tamanho da equipe).

Código: regras em `crates/engine/src/matchs/boss.rs`, ajuste e seleção em `src/app/boss_setup.rs` e `src/app/boss_pick.rs`, barra em `src/fight/hud/boss_bar.rs`.
