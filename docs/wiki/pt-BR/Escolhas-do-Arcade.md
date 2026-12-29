# Escolhas do Arcade

[English](../Arcade-Choices.md)

Entre as lutas de uma campanha do Arcade, a história para e pergunta alguma coisa. Cada resposta muda uma regra de uma luta seguinte, uma fala ou o final, então duas subidas com o mesmo lutador não contam a mesma história. Cima/Baixo anda entre os cartões, Enter/A ou um toque confirma. O efeito de cada resposta está escrito no cartão.

| Momento | Quando, com oito rivais | Respostas |
|---|---|---|
| **O vencido** | depois das vitórias 1, 3 e 5 | *Estender a mão*: o rival jura ajudar na batalha final. *Tomar a força*: +8% de ataque até o fim, e esse rival nunca vai ajudar |
| **A resposta** | antes das lutas 2 e 6, e antes de cada rival da história do próprio lutador | *Provocar*: o rival bate 15% mais forte, defende 20% pior e joga um nível de CPU acima. *Respeitar*: os dois começam com a energia cheia. *Ficar em silêncio*: o rival tem 20% mais vida e joga dois níveis de CPU abaixo |
| **A estrada** | depois da vitória 3 | dois rivais com a força de cada um. O mais forte é a estrada difícil (+8% de ataque pela vitória), o outro é a calma (+8% de vida pela vitória) |
| **O pacto** | duas lutas antes do chefe final | *Recusar*: +10% de vida até o fim. *Aceitar*: +20% de ataque, mas contra o chefe 25% menos vida e ninguém vem ajudar |
| **O trono** | depois que o chefe final cai | *Quebrar o trono*: quem foi ajudado desce a escada com o herói. *Sentar no trono*: o herói vira o próximo usurpador |

A conversa acontece no cenário daquela luta. Uma escada com menos de seis rivais não tem estrada, com menos de cinco não tem pacto, e com menos de três não tem escolha nenhuma. Uma campanha com [arquivo de rota](Arquivos-de-Rota.md) mantém o próprio roteiro.

## O juramento

Os rivais que juraram ajudar esperam ao lado da barra de vida nas lutas contra o chefe final. Quando o herói seria nocauteado, o primeiro que ainda espera entra: um painel de quadrinho com o aliado e uma fala, o herói de pé com 30% da vida e protegido por 110 ticks, e todo inimigo próximo jogado para longe. Cada aliado faz isso uma vez, e até três podem esperar. Quem já ajudou fica apagado ao lado da barra e não espera na fase seguinte; a revanche depois de uma derrota devolve todos.

## O usurpador

Sentar no trono fica guardado. Na campanha seguinte do Arcade, quem sentou ali guarda o último degrau antes do chefe, em violeta, dentro do salão do próprio chefe: 60% mais vida além da força e das três técnicas de um [nêmesis](Nemesis.md) de nível 3, e dois níveis de CPU acima. Pode ser o seu próprio lutador. Vencer o usurpador esvazia o trono. Ele não aparece em uma campanha que tem esse lutador como chefe final, como parceiro ou como nêmesis à caça, nem em escadas com menos de três rivais.

## Dados e código

O usurpador fica em `usurper.json`, junto dos outros dados salvos (no navegador, local storage). Apague o arquivo para esvaziar o trono; um arquivo danificado conta como vazio. Os replays guardam as regras da luta em `fate`, dez números; replays antigos tocam como antes.

- Regras dentro da luta: `crates/engine/src/matchs/fate.rs` (`FateRule`, `Edge`, `Match::seal_fate`, `Event::Oath`). Uma luta sem regra não tem trabalho nem alocação a mais
- Quando cada pergunta vem e quanto vale: `src/app/arcade/fate.rs`; fluxo: `src/app/arcade/moments.rs` e `usurper.rs`; rostos, painel e tela de versus: `src/app/arcade/fate_overlay.rs`
- Cenas: os `Cutscene` 50 a 54 são as perguntas e 55 a 65 o que vem depois. Textos em `src/app/cutscene/fate.rs` e `fate_offers.rs`, cartões em `choice.rs`, enquadramentos em `fate_scenes.rs`, cenário atrás da conversa em `backdrop.rs`
- Captura: `UME_TOUR=choices ultimate-mugen --shots <dir> --res 1280x720 --mute` joga três campanhas inteiras; `UME_CHOICES=sworn,crowned,again` escolhe quais, `UME_HERO` e `UME_FINALE` os lutadores
- Navegador: `node scripts/web/choices-smoke.js web/dist` joga o juramento, o duelo, o trono e o usurpador; `CHOICES=oath` escolhe um. `?e2e=1&e2e_arcade_beaten=3&e2e_arcade_rivals=5` e *Arcade* abre logo depois da terceira vitória
