# Pacote de conteúdo embutido

[English](../Content-Pack.md) · **Português** · Mapa curto no [AGENTS.md](../../../AGENTS.md).

O jogo tem três partes independentes: a engine, os cenários e os lutadores originais do Ultimate MUGEN (UME). Os lutadores moram num repositório privado como `umf/<Nome>_UMF.zip`; este só guarda os hashes deles. O único lutador versionado aqui é o Kung Fu Man, e só ele vem no site e nas versões publicadas: os outros são adicionados pelo jogador, de um zip ou de um repositório do GitHub no [mercado](Mercado.md#repositórios-privados).

## Jogar só com personagens M.U.G.E.N

| Você tem | Faça isto |
|---|---|
| O site publicado ou uma versão baixada | Nada: já vêm só com o Kung Fu Man |
| Um build que tem os lutadores do UME | **Ajustes › Jogabilidade › Só personagens M.U.G.E.N**. Todas as telas e modos deixam de mostrar os lutadores do UME; desligue para tê-los de volta. A linha de filtros fica só com Todos, Favoritos e Recentes, e o time pode repetir um lutador depois que todos foram escolhidos |
| O código, no desktop | `cargo build --release --no-default-features --features builtin-stages`, ou apenas compile sem rodar o script de download |
| O código, na web | `UME_FIGHTERS=off scripts/build-web.sh` |

Seus personagens vêm da pasta `mugen/`, de um zip ou do mercado, como sempre. Sem nenhum lutador do UME, os papéis que citam um deles (rivais e capangas da História, Modo Chefe, chefe do Arcade) vão para um dos seus personagens, sempre o mesmo para o mesmo papel. Os lutadores originais também podem ser adicionados um a um: importe um `umf/*_UMF.zip` como qualquer outro pacote.

O elenco nunca fica vazio: o Kung Fu Man (`assets/mugen`) vem em todo build.

## Baixar os lutadores originais

`node scripts/fetch-fighters.mjs` baixa os zips no commit escrito em `fighters.lock.json`, confere cada sha256 e descompacta em `assets/chars` (ignorada pelo git). O JSON do lutador é gravado no formato canônico de `scripts/umf2-migrate.mjs`, seja qual for o do zip, porque o binário da web o embute como está. O script não faz nada quando já estão lá. Nenhum workflow chama o script: ele é para quem compila o jogo com esses lutadores dentro ou roda os testes que precisam deles.

O repositório dos lutadores é privado, então o endereço dele não está escrito aqui. O script lê os dois valores do ambiente:

| Variável | Valor |
|---|---|
| `UME_FIGHTERS_REPO` | `dono/nome` do repositório dos lutadores |
| `UME_FIGHTERS_TOKEN` | Token fine-grained limitado a esse repositório, permissão **Contents: read-only**. Dispensável enquanto o repositório for público |

O token vai só para `api.github.com`, nenhum redirecionamento é seguido, e o erro diz o que corrigir sem mostrar nenhum dos dois. O GitHub Actions não tem segredo para isso: o CI, o site e as versões compilam sem esses lutadores.

Sem acesso aos lutadores? Tudo continua compilando: o `scripts/build-web.sh` e o `scripts/install-local.ps1` seguem só com personagens M.U.G.E.N.

| Comando | Resultado |
|---|---|
| `node scripts/fetch-fighters.mjs` | Lutadores fixados, hashes conferidos |
| `... --optional` | Igual, mas a falta de `UME_FIGHTERS_REPO` vira aviso e não erro |
| `... --from <pasta>` | Descompacta um checkout local do repositório dos lutadores para testar uma mudança, sem conferir hashes |
| `... --pin <commit>` | Move a fixação para outro commit do repositório dos lutadores e reescreve os hashes |
| `... --clean` | Remove os lutadores; o próximo build só tem personagens M.U.G.E.N |

Atrás de um proxy, o Node precisa de `NODE_USE_ENV_PROXY=1`.

**Tudo o que o lutador precisa está no zip dele**: o JSON com perfil e rivalidades, os sprites, a voz (`voice.json`, `voice.ogg`) e o modelo 3D (`model*`). O código da engine nunca cita um lutador; o `node scripts/native-lockin.mjs` falha o CI quando cita, ou quando um arquivo de lutador é commitado aqui. Só os arquivos de campanha listados nesse script (elenco da história, rodízio de chefes, cutscenes, dupla de abertura da arena 3D) podem citar, e todos têm alternativa quando o lutador não está no elenco.

O lock também fixa, em `scripts`, os arquivos CNS de lutadores convertidos que os testes do motor usam; eles vão para `assets/chars/scripts` e não entram em nenhum build.

**Mudar um lutador.** Edite o zip no repositório dos lutadores, teste aqui com `--from`, abra o pull request lá, depois use `--pin` com o commit dele e commite o `fighters.lock.json`. **Volte atrás** revertendo essa mudança.

## O que o crate embute

O `crates/content` (`ume-content`) embute os lutadores e os dados dos cenários no jogo. A engine e o código do jogo não leem `assets/chars` nem `assets/stages/data` diretamente; usam as tabelas exportadas pelo crate.

| Tabela | Pasta de origem | Feature | Usada por |
|---|---|---|---|
| `BUILTIN` | `assets/chars/*.json` (lutadores 3D só com a feature `model3d`) | `fighters` | `src/data/registry.rs` |
| `MODELS` | `assets/chars/sprites/<id>/model*` dos lutadores 3D | `fighters` + `model3d` | `src/model3d/specs.rs` |
| `STAGE_DATA` | `assets/stages/data/<id>/` | `stages` | `src/stage/stage_data.rs` |
| `STAGE_LOOP_*` | `assets/stages/animation/<id>/` | `stages` | `src/stage/stages/looping.rs` |
| `art::<NOME>` | `assets/stages/*.png`, `thumbs/*.png`, `story/*.png`, `eclipse/*.png`, `void/*.png` | `stages` | `src/stage/stages/`, `src/stage/power_arena*.rs`, `src/stage/boss_arena/`, `src/stage/void_arena/` |

- As features do jogo são `builtin-fighters` e `builtin-stages`; `builtin-content` liga as duas e é o padrão. `cargo build --no-default-features` desliga as duas: as tabelas ficam vazias e as ilustrações dos cenários viram uma cor lisa.
- Uma pasta `assets/chars` vazia compila com um aviso e sem lutador nenhum, 2D ou 3D.
- `UME_CONTENT_ROOT=<dir>` aponta o crate para outra pasta com `assets/chars` e `assets/stages`.
- Os pacotes de sprites nativos só são embutidos quando `UME_SPRITE_PACKS` está definido. A arte pequena de efeitos (`assets/props`, `stagelook.toml`, `stageprops.toml`) é da engine e sempre fica.

O `cargo test` roda sem os lutadores. Os testes que precisam de um são marcados com `#[cfg(fighters)]`, que os build scripts ligam quando `assets/chars` foi baixada: rode o script de download antes quando a mudança mexer num lutador nativo, porque o CI não roda esses.
