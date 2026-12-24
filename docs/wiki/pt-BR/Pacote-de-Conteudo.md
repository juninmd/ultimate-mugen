# Pacote de conteúdo embutido

[English](../Content-Pack.md) · **Português** · Mapa curto no [AGENTS.md](../../../AGENTS.md).

O jogo tem três partes independentes: a engine, os cenários e os 22 lutadores originais do Ultimate MUGEN (UME). Os lutadores moram em [juninmd/mugen-assets](https://github.com/juninmd/mugen-assets) como `umf/<Nome>_UMF.zip`; este repositório só fixa a versão deles.

## Jogar só com personagens M.U.G.E.N

| Você tem | Faça isto |
|---|---|
| Qualquer build, inclusive a versão web | **Ajustes › Jogabilidade › Só personagens M.U.G.E.N**. Todas as telas e modos deixam de mostrar os lutadores do UME; desligue para tê-los de volta. A linha de filtros fica só com Todos, Favoritos e Recentes, e o time pode repetir um lutador depois que todos foram escolhidos |
| O código, no desktop | `cargo build --release --no-default-features --features builtin-stages`, ou apenas compile sem rodar o script de download |
| O código, na web | `UME_FIGHTERS=off scripts/build-web.sh` |

Seus personagens vêm da pasta `mugen/`, de um zip ou do mercado, como sempre. Sem nenhum lutador do UME, os papéis que citam um deles (rivais e capangas da História, Modo Chefe, chefe do Arcade) vão para um dos seus personagens, sempre o mesmo para o mesmo papel. Os lutadores originais também podem ser adicionados um a um: importe um `umf/*_UMF.zip` como qualquer outro pacote.

O elenco nunca fica vazio: o Kung Fu Man (`assets/mugen`) vem em todo build.

## Baixar os lutadores originais

`node scripts/fetch-fighters.mjs` baixa os zips no commit escrito em `fighters.lock.json`, confere cada sha256 e descompacta em `assets/chars` (ignorada pelo git). Não faz nada quando já estão lá. O `scripts/build-web.sh`, o CI e o workflow de release chamam o script.

| Comando | Resultado |
|---|---|
| `node scripts/fetch-fighters.mjs` | Lutadores fixados, hashes conferidos |
| `... --from ../mugen-assets` | Descompacta um checkout local para testar uma mudança, sem conferir hashes |
| `... --pin <commit>` | Move a fixação para outro commit do mugen-assets e reescreve os hashes |
| `... --clean` | Remove os lutadores; o próximo build só tem personagens M.U.G.E.N |

Atrás de um proxy, o Node precisa de `NODE_USE_ENV_PROXY=1`.

**Tudo o que o lutador precisa está no zip dele**: o JSON com perfil e rivalidades, os sprites, a voz (`voice.json`, `voice.ogg`) e o modelo 3D (`model*`). O código da engine nunca cita um lutador; o `node scripts/native-lockin.mjs` falha o CI quando cita, ou quando um arquivo de lutador é commitado aqui. Só os arquivos de campanha listados nesse script (elenco da história, rodízio de chefes, cutscenes) podem citar, e todos têm alternativa quando o lutador não está no elenco.

**Mudar um lutador.** Edite o zip no mugen-assets, teste aqui com `--from`, abra o pull request lá, depois use `--pin` com o commit dele e commite o `fighters.lock.json`. **Volte atrás** revertendo essa mudança.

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

O `cargo test` precisa do conteúdo embutido: rode o script de download antes e use as features padrão.
