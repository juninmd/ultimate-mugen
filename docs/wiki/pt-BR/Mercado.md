# Mercado GitHub

[English](../Marketplace.md) · **Português (BR)**

Instale personagens, cenários e músicas direto de qualquer repositório do GitHub, público ou [privado](#repositórios-privados). Abra **Mercado GitHub** no menu principal.

## Como usar

1. Aperte `U` (ou clique em **+ Adicionar**) e informe o link: `https://github.com/dono/repo`, `dono/repo` ou link de subpasta como `https://github.com/dono/repo/tree/main/mugen`.
2. O jogo lê a árvore do repositório e mostra tudo o que encontrou.
3. Marque os itens desejados (`Espaço`, clique ou **Todos**) e aperte **Instalar** (`I`). Os downloads rodam em paralelo com barra de progresso.
4. O conteúdo instalado fica ativo na hora. Use **Ativar** (`E`) e **Desativar** (`O`) em qualquer seleção, inclusive em lote, ou **Remover** (`X`) para apagar do aparelho.

Tudo fica salvo localmente: a lista de repositórios, os itens instalados e o estado de ativação continuam lá na próxima abertura.

## Navegação: lista, grade, formatos e itens desatualizados

- **Lista e grade.** O seletor **Lista / Grade** (`V`, ou o botão auxiliar do controle) alterna entre a lista densa e uma grade de cards com retrato, e a escolha é lembrada. Nas duas, toque ou clique marca o item e arrastar rola a tela (bom para toque); a roda do mouse, `PageUp`/`PageDown` e as setas também rolam.
- **Selos MUGEN e UMF.** Todo personagem, cenário e pacote mostra o formato. Um pacote é UMF quando o caminho ou o nome diz (pasta `umf/`, `*_UMF.zip`); o resto é MUGEN. O mesmo lutador pode existir nos dois formatos: eles nunca são unidos, cada variante tem seu selo, estado e download, e as variantes de um lutador ficam lado a lado (`Goku_SS4` e `Goku_SSJ4_UMF` contam como o mesmo lutador).
- **Itens desatualizados.** Um item instalado cuja versão no repositório (hash dos caminhos e shas, veja acima) difere da instalada recebe **DESATUALIZADO** e uma borda laranja. A listagem baixa de novo automaticamente, e **Instalar** faz isso na hora.
- **Filtros.** Tipo (`F`), formato Todos/MUGEN/UMF (`J`) e **Desatualizados** (`P`) combinam com as abas Explorar/Instalados (`Tab`).
- **Busca.** Aperte `/` ou clique na caixa de busca para filtrar ao vivo as listas Explorar e Instalados pelo nome ou id do pacote. A caixa mostra quantos itens combinam sobre o total, `×` ou `Esc` limpa, e `Enter` limpa quando nada combina em vez de travar. Em aparelhos de toque o teclado na tela do jogo abre para a caixa.
- **Pacote vs personagem.** O tipo do zip vem do conteúdo (lido por HTTP Range, sem baixar o arquivo): um lutador mostra `PERSONAGEM`, vários mostram `PACOTE · N` e o rodapé lista quem está dentro. O filtro **Não instalados** (`K`) esconde o que você já tem.
- **Ações em lote.** *Instalar tudo* (`Z`), *Atualizar tudo* (`Y`) e *Remover tudo* (`B`) respeitam os filtros ativos; remover pede confirmação e o progresso aparece no rodapé.
- **Retratos.** Os cards mostram a imagem de prévia do item: um PNG em uma pasta `previews/`, `portraits/` ou `thumbs/` com o mesmo nome do item (`previews/umf/Goku_SSJ4_UMF.png` para `umf/Goku_SSJ4_UMF.zip`). Só os cards visíveis são baixados (3 por vez, do `raw.githubusercontent.com`), reduzidos para no máximo 240 px de largura, mantidos num cache em memória de 48 retratos e, no desktop, em disco junto da listagem, por sha do blob. Itens sem prévia mostram as iniciais.

## Repositórios sugeridos

| Repositório | Personagens | Stages | Músicas | Packs |
|---|---|---|---|---|
| [juninmd/ultimate-mugen](https://github.com/juninmd/ultimate-mugen) | — | — | — | [elecbyte.zip](https://github.com/juninmd/ultimate-mugen/blob/master/assets/mugen/elecbyte.zip) |
| [Carlmundo/NooksVsCrans](https://github.com/Carlmundo/NooksVsCrans) | [chars](https://github.com/Carlmundo/NooksVsCrans/tree/master/chars) | [stages](https://github.com/Carlmundo/NooksVsCrans/tree/master/stages) | [sound](https://github.com/Carlmundo/NooksVsCrans/tree/master/sound) | [Rayman.zip](https://github.com/Carlmundo/NooksVsCrans/blob/master/chars/Rayman.zip) |

Só `juninmd/ultimate-mugen` está na lista de sugestões do jogo (`SUGGESTED` em `src/market.rs`). A outra linha é uma referência: os links abrem cada pasta no GitHub. Para adicioná-la no mercado, digite `owner/repo`.

## O que é detectado

| Tipo | Regra | O que é instalado |
|---|---|---|
| Personagem | pasta com `.def` e `.sff`, `.air` e `.cns`/`.cmd` na árvore | a pasta inteira, mais arquivos declarados no `[Files]` que estejam em outras partes do repositório |
| Cenário | `.def` com `.sff` de mesmo nome, ou qualquer `.def` dentro de pasta `stages/` | os arquivos do cenário, o sprite `spr` e a música `bgmusic` |
| Música | `.ogg`, `.mp3`, `.flac`, `.wav` (wav menor que 32 KB é ignorado como efeito sonoro) | o arquivo de áudio |
| Pacote | `.zip` | o arquivo compactado, descompactado em memória como na importação manual |

Arquivos de screenpack (`system.def`, `select.def`, `fight.def`, ...) nunca viram cenários nem personagens. Arquivos dentro de pastas ocultas (`.git`, `.github`) são ignorados.

Músicas ativas tocam como trilha da luta em revezamento sempre que o cenário não tiver música própria. Cenários M.U.G.E.N com `bgmusic` continuam tocando a própria faixa.

## Onde os dados ficam salvos

| Plataforma | Estado e downloads |
|---|---|
| Linux | `$XDG_DATA_HOME/ultimate-mugen/market` (padrão `~/.local/share/ultimate-mugen/market`) |
| macOS | `~/Library/Application Support/ultimate-mugen/market` |
| Windows | `%APPDATA%\ultimate-mugen\market` |
| Android | armazenamento interno do app, pasta `market/` |
| Web | banco IndexedDB `ultimate-mugen-market` |

Defina `UME_MARKET_HOME` para trocar a pasta no computador. Cada item instalado é gravado em um pacote único; a lista de repositórios, os itens instalados e o ETag de cada listagem ficam em `state.json`; os tokens ficam em `tokens.json`. Os nomes dos pacotes passam por percent-encoding só com minúsculas, então itens e pastas que diferem apenas por maiúsculas/minúsculas nunca dividem o mesmo arquivo no Windows ou no macOS.

## Repositórios privados

Cada jogador pode adicionar o próprio repositório privado, na web e no desktop. O jogo nunca vem com um.

1. Aperte `U` e digite `dono/repo`. O GitHub responde "não encontrado" para um repositório privado, então o jogo abre sozinho a tela do token. O `T` (ou o botão amarelo embaixo da lista) abre essa tela em qualquer outro momento.
2. **Criar token no GitHub** abre a página de token novo com o nome, o dono e a permissão já preenchidos. Em **Repository access**, escolha **Only select repositories** e marque só esse. A permissão necessária é **Contents: Read-only**, mais nenhuma.
3. Cole o token e salve. O jogo lista o repositório de novo, e os itens instalam, atualizam e mostram retrato como os de qualquer outro.

A mesma tela troca ou remove o token. Remover o repositório da lista também apaga o token dele; os lutadores instalados continuam.

| O que o jogo diz | O que fazer |
|---|---|
| Não encontrado. Se o repositório for privado, aperte T | Confira o nome, ou salve um token para ele |
| O token salvo não alcança este repositório | Edite o token no GitHub e inclua este repositório |
| O token não pode ler este repositório | Dê ao token **Contents: Read-only** |
| O GitHub recusou o token | Ele expirou, foi revogado ou foi colado errado: crie outro |

Os zips de um repositório privado não são abertos antes do download, porque a API do GitHub não entrega pedaços de um arquivo. O tipo deles vem da pasta (`chars/`, `umf/`, `stages/`).

### Como o token fica guardado

| | |
|---|---|
| Para onde vai | Só para `api.github.com`, no cabeçalho `Authorization`. A listagem e os arquivos de um repositório com token vêm de lá (`/git/trees`, `/git/blobs`); nunca de um endereço com o token dentro. Outro repositório nunca recebe esse token |
| Onde nunca aparece | Logs, mensagens de erro, replays, saves, salas online, `state.json`. Na tela ele vira pontinhos |
| Desktop | `tokens.json` na pasta do mercado, em texto puro. No Linux e no macOS só o seu usuário lê o arquivo (modo `0600`); no Windows ele tem a proteção da sua pasta `%APPDATA%`. Qualquer programa rodando como você consegue ler |
| Web | IndexedDB do site, em texto puro. Quem usa aquele perfil do navegador consegue ler, e também qualquer outra página publicada no mesmo endereço (`https://<dono>.github.io` é um endereço só para todos os sites desse dono) |

Por isso o token deve alcançar um repositório só, apenas para leitura, e ter data para expirar. Se perder o aparelho, apague o token no GitHub.

## Limites da API, token geral e cache

A listagem usa a API do GitHub (60 requisições por hora sem token) e os downloads usam `raw.githubusercontent.com`, que não tem essa trava. As listagens guardam o ETag recebido: se o repositório não mudou, o GitHub devolve `304` e a listagem vem do cache local. Um repositório é atualizado ao abrir se o cache tiver mais de 10 minutos, ou manualmente com `R`.

### Atualização automática

Cada entrada da listagem guarda o `sha` do blob Git de cada arquivo. A versão de um item é um hash dos caminhos e shas dos arquivos, salva junto do item instalado. Com o jogo aberto (e ao iniciar), cada repositório com itens instalados é listado de novo a cada 10 minutos; só os itens instalados cuja versão difere do repositório são baixados de novo. Itens atualizados mantêm o estado ativo ou inativo. Os downloads usam `?v=<sha>`, então um push recente nunca vem do cache do `raw.githubusercontent.com`. Itens instalados antes de existirem versões são reinstalados uma vez.

Para aumentar o limite, aperte `H` e cole um personal access token sem nenhuma permissão, ou defina `UME_GITHUB_TOKEN` / `GITHUB_TOKEN` no computador. Esse token geral só serve para listar repositórios que não têm token próprio; ele nunca baixa arquivos. Uma versão antiga guardava o token em `state.json`: ele passa para `tokens.json` na primeira abertura.

## Limites de segurança

- Só links `https` para `github.com`, `api.github.com`, `raw.githubusercontent.com`, `media.githubusercontent.com` e `codeload.github.com` são acessados. Redirecionamentos para outros hosts são bloqueados.
- Caminhos vindos do repositório são validados: sem `..`, caminhos absolutos, barras invertidas, letras de unidade, caracteres de controle, espaços no início ou nomes de dispositivo reservados do Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1-9`, `LPT1-9`). Entradas inseguras somem da listagem.
- Limites: 64 MB por arquivo, 256 MB e 4000 arquivos por item, 48 MB para a listagem. Itens acima disso aparecem como "grande demais" e não podem ser instalados.
- O conteúdo nunca é executado como código. Os personagens passam pelos mesmos leitores da importação manual.
- Respeite a licença de cada autor. Baixar de um repositório não dá direito de redistribuir.

## Observações por plataforma

| Plataforma | Adicionar repositório |
|---|---|
| Desktop | digitar no próprio jogo, ou `Ctrl+V` / botão **Colar** |
| Web e celular | um formulário por cima do jogo, com o teclado e o colar do próprio navegador |
| App Android | só as sugestões: ele não tem campo de texto, então use a versão web para um repositório privado |

## Repositório em destaque: zinclee123/mugen_chars

Coleção comunitária de personagens M.U.G.E.N. Cole o link da pasta no **Mercado GitHub** (`U`) para instalar um personagem.

| Tipo | Link |
|---|---|
| Repositório | [zinclee123/mugen_chars](https://github.com/zinclee123/mugen_chars) |
| Personagens | [Hinako](https://github.com/zinclee123/mugen_chars/tree/master/Hinako) · [K'](https://github.com/zinclee123/mugen_chars/tree/master/K') · [Lin](https://github.com/zinclee123/mugen_chars/tree/master/Lin) · [MasterRyu](https://github.com/zinclee123/mugen_chars/tree/master/MasterRyu) · [Rugal2nd](https://github.com/zinclee123/mugen_chars/tree/master/Rugal2nd) · [kusanagi-XIII](https://github.com/zinclee123/mugen_chars/tree/master/kusanagi-XIII) |
| Stages | nenhum no repositório |
| Músicas | nenhuma no repositório |
| Packs | nenhum instalável (o `.rar` do repositório não é um pack do marketplace) |

`98-kim` e `yujiro` são patches de IA sem sprites: não aparecem como personagens e exigem o personagem original instalado antes. `MasterRyu` traz quatro lutadores (Ryu, NormalRyu, EvilRyu, MasterRyu) em uma pasta só, então os quatro aparecem após instalá-la.

Resultados do smoke test e evidências: [docs/evidence/mugen-chars-smoke](../../evidence/mugen-chars-smoke).
