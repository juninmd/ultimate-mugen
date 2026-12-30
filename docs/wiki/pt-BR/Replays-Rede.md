# Replays e Jogo em Rede

[English](../Netplay-and-Replays.md) · **Português (BR)**

> O netplay usa rollback (GGRS): cada jogador roda a luta localmente, prevê o controle do adversário e corrige quando o controle real chega. Replays guardam só os controles de cada frame.

## Jogar online no navegador (salas)

Menu **Online** → **Criar sala** mostra um código de seis letras e o botão **Compartilhar link** (`?sala=CODIGO`). O amigo abre o link (ou **Entrar com código**), cada um escolhe o lutador e aperta **Pronto**; o anfitrião sorteia o cenário e a luta começa nos dois navegadores. Depois da luta os dois voltam para a sala para a revanche.

- Servidor de salas: `server/signaling/` (Worker da Cloudflare com um Durable Object por sala). Só junta os dois navegadores e repassa oferta, resposta e candidatos ICE do WebRTC; o tráfego da luta vai direto entre os jogadores.
- Ponte no navegador: `web/online.js` (`window.ume_online`). Canal `game` sem ordem e sem retransmissão para o GGRS, canal `lobby` confiável para a escolha de lutadores.
- Socket do GGRS: `src/web_online.rs` (`RtcSocket`).
- Só lutadores e cenários embutidos aparecem, para os dois carregarem o mesmo conteúdo. Não há TURN: dois jogadores atrás de NAT simétrico não conectam.

Publicar o servidor uma vez: `cd server/signaling && npx wrangler deploy` (plano gratuito), depois criar a variável do repositório `UME_SIGNAL_URL` com `wss://<host do worker>`. Sem ela a opção **Online** avisa que o servidor de salas não está configurado. Teste local: `npx wrangler dev --var "ALLOWED_ORIGINS:http://127.0.0.1:*"` e `node scripts/web/online-smoke.js web/dist ws://127.0.0.1:8787`.

## Formato binário (`ume_netplay::Replay`)

Uma trilha pura de entradas gravadas:

| Campo | Tipo |
|---|---|
| magic | `UMRP` |
| version | `u32` (1) |
| players | `u32` |
| contagem de metadados, depois strings chave/valor | tamanho `u32` + UTF-8 |
| contagem de quadros | `u32` |
| runs | repetição `u32` + uma entrada `u32` por jogador |

## Replays salvos no jogo (`replays/`)

Cada luta terminada é arquivada automaticamente em `replays/`, ao lado do executável, como um arquivo JSON pequeno
(`<rótulo>-<unix-time>.umr.json`). O menu **Replays** lista do mais novo para o mais antigo.

| Campo | Significado |
|---|---|
| `format` / `version` | `ultimate-mugen-replay` / `1`; versões diferentes são recusadas com mensagem clara |
| `label`, `saved_at` | nome exibido no navegador e carimbo Unix (usado na ordenação) |
| `mode` | `Arcade`, `Cpu`, `Versus`, `Training`, `Watch`, `TeamSeq`, `TeamSimul`, `TeamTag` |
| `chars`, `stage`, `palettes` | ids dos lutadores, id do cenário e paleta de cada lado |
| `seed` | semente inicial da luta (o replay restaura antes do primeiro tick) |
| `teams`, `simul`, `tag` | elencos por id de lutador (modos de equipe) |
| `rules` | rounds, tempo do round, % de vida, round único, pushbox, vida compartilhada, velocidade |
| `inputs` | trilha de entradas com run-length: `slots`, depois `count` + uma entrada por slot por trecho |

A decodificação de replays limita arquivos a 16 MiB, 500.000 trechos e 2.000.000 quadros no total para evitar alocações de memória ilimitadas por fluxos malformados. Relatórios de dessincronização (`desync-*.json`) em `replays/` são preservados sem serem listados como replays com erro.
O leitor recusa arquivos incompletos ou com trechos maiores que a contagem declarada, bytes extras no fim, arquivos acima de 129 MiB, trilhas decodificadas acima de 64 MiB e mais de 16.384 entradas de metadados. O gravador retorna erro quando jogadores, quadros ou metadados excedem esses limites. O tamanho codificado permite um trecho para cada quadro no pior caso, mantendo a trilha decodificada limitada a 64 MiB.

O replay alimenta as entradas gravadas por `Pilot::Replay`; a simulação é determinística, então a luta é
reconstruída exatamente. Um teste de ida e volta grava 1200 ticks, recarrega o arquivo e compara o checksum final
(`cargo test -p ume-engine --test it replay_roundtrip::`).

## Busca rápida no navegador de replays

Aperte `/` ou clique na caixa de busca no topo da tela **Replays** para filtrar a lista ao vivo. A busca compara o rótulo do replay, o modo, os nomes e ids dos lutadores (inclusive membros de equipe) e o nome e id do cenário; cada palavra digitada precisa casar com algum campo, ignorando maiúsculas e acentos. `Esc` limpa a busca (aperte de novo para sair), `Enter` mantém o filtro e a caixa mostra quantos replays casam (`exibidos/total`). Curtir, renomear ou apagar age sobre a lista filtrada. Código: `src/app/replay_browser/filter.rs`.

Teclas do navegador:

| Tecla | Ação |
|---|---|
| `/` | buscar por nome, lutador, cenário ou modo |
| ↑ / ↓, Enter | escolher e jogar |
| R | renomear (Enter confirma, Esc cancela) |
| Delete (duas vezes) | apagar o arquivo selecionado |
| S | alternar ordenação entre data e nome |
| G | lutar contra o replay selecionado como fantasma |
| Esc | voltar ao menu |

Teclas durante a reprodução:

| Tecla | Ação |
|---|---|
| Espaço / Start / OK | pausar e continuar |
| 1 / 2 / 4 | velocidade 1x, 2x, 4x |
| `.` pausado | avançar um quadro |
| ← / → | buscar 1 segundo atrás / à frente (60 quadros) |
| R | reiniciar do quadro 0 |
| Esc / Voltar | sair do replay e voltar ao navegador |

### Barra de transporte e busca no tempo

Durante a reprodução, a base da tela mostra uma barra de transporte com uma linha do tempo dourada indicando o
quadro atual e o tempo decorrido/total, além de botões clicáveis e tocáveis: Tocar/Pausar, 1x/2x/4x, Passo,
Reiniciar e Sair. Clique ou arraste a linha do tempo (ou aperte ← / → para um segundo) para ir a qualquer quadro.
Buscas para frente avançam o replay em andamento com um número limitado de ticks por quadro; buscas para trás
reconstroem a partir das entradas gravadas e re-simulam em silêncio nos mesmos incrementos, mantendo a música do
palco tocando em vez de reiniciá-la, então arrastar não congela o quadro e o estado continua idêntico ao da
reprodução linear (o tour verifica o mesmo hash de estado final ao buscar e jogar até o fim). No último quadro gravado a reprodução
para e mostra **REPLAY TERMINOU** com os botões Reiniciar e Sair, em vez de seguir com entradas neutras. Paridade
com gamepad e toque: `Start`/`OK` alterna pausa e `Voltar` sai do replay. Código: `src/app/replay_transport.rs` e
`src/app/replay_seek.rs`.

A pasta guarda os 64 arquivos mais novos; os antigos são removidos quando um novo replay é gravado. Arquivos que não
podem ser lidos (por exemplo, gravados por outra build) aparecem com o motivo em vez de falharem em silêncio. No build
web a mesma lista fica no `localStorage` (`ume.ultimate-mugen.replays`).

## Sparring com fantasma

Escolha qualquer replay 1v1 (CPU ou Versus) na tela **Replays** e aperte **G** (ou clique em **Sparring fantasma**) para
lutar contra a gravação ao vivo em vez de só assistir. A luta mantém os lutadores, o cenário, a semente e as regras do
replay; você controla o P1 e o P2 gravado repete suas entradas exatas via `Pilot::Replay`. Um selo **FANTASMA** no painel
do P2 mostra o progresso da fita (`quadro/total`) e a tag do P2 vira **GHOST**; quando a fita termina o fantasma fica
neutro e o HUD avisa **FITA DO FANTASMA TERMINOU**. O sparring é uma luta normal e vira um novo replay ao terminar; a
tela **Results** oferece **Sparring de novo** para repetir contra a mesma fita. Replays de equipe, treino, observação ou
rede são recusados com uma mensagem. `Esc` numa luta contra fantasma volta para a tela Replays. Código:
`src/app/ghost.rs`, `src/fight/hud/ghost.rs`, `src/session/pilot_bits.rs`.

Os detalhes do netplay por rollback continuam em [Netplay-and-Replays](../Netplay-and-Replays.md).

## Espectadores e dados de netplay nos replays

Um terceiro tipo de conexão observa sem enviar entrada:

```
ultimate-mugen --spectate --peer <ip-do-host>:7000 [--port 7002] [--chars a,b --stage id]
```
Ele monta uma `SpectatorSession` do GGRS (`PlayerType::Spectator`), renderiza as entradas confirmadas pelo host e nunca envia entrada local; o overlay mostra `ESPECTADOR · ping · quadros atrás`.

Replays gravados online guardam a configuração da sessão (`netplay`: lado, peer, porta, delay, janela de rollback, número de jogadores, flag de espectador) junto das entradas, então um desync pode ser reproduzido com os mesmos ajustes. Quando o GGRS detecta um desync, o jogo grava `replays/desync-<unix>.json` com essa configuração, o quadro, o `Match::checksum()` e os últimos 120 quadros de entrada. O relatório de desync é um diagnóstico, não um replay: o menu Replays nunca o lista (nem como luta, nem como arquivo ilegível), então ele não parece um replay corrompido depois de um desync.
