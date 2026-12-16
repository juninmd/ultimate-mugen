# Forja de lutador

[English](../Fighter-Forge.md) · **Português (BR)**

A forja transforma um arquivo TOML em um lutador nativo completo: a lista de poses PNG, a checagem da arte e o `meta.json`, e o JSON `umf/2` com normais, especiais, golpes EX, supers, o ultimate e o perfil. Ela fica junto da skill de agente em `.agents/skills/ume-fighter-forge/` (`scripts/forge.py`, exemplo `examples/kael.toml`). Arte nunca é desenhada por código: a forja só recorta, redimensiona e confere PNGs feitos por uma pessoa ou por um modelo de imagem.

| Comando | O que faz |
|---|---|
| `forge.py shotlist spec.toml --out shotlist.md` | Lista cada PNG de pose que o lutador precisa (cerca de 130 mais `portrait.png`) com descrição e altura esperada |
| `forge.py normalize --src raw/ --out <sprites> --spec spec.toml [--mode ratio\|ref]` | Coloca cada pose na tela 400x400, pés em y=392, corpo em pé com 320 px, só vizinho mais próximo |
| `forge.py art spec.toml --sprites <pasta> --write-meta` | Falha com pose faltando, tela errada, pose de chão flutuando e golpe repetindo imagem; grava `meta.json` |
| `forge.py build spec.toml --out assets/chars/<id>.json` | Grava o lutador; falha abaixo do piso do elenco (17 normais, 9 especiais, 3 supers, 3 projéteis) ou com dois golpes no mesmo comando |

Tipos de especial e super: `projectile` (com uma variante por botão), `beam`, `rising`, `rush`, `teleport`, `counter`, `grab`, `dive`. Comandos usam `qcf`, `qcb`, `dp`, `rdp`, `hcf`, `hcb`, `bf`, `fb`, `dqcf`, `dqcb`, `dd` mais um botão, ou o comando cru. Arquétipos (`balanced`, `rushdown`, `grappler`, `zoner`, `aerial`, `power`) definem os atributos. Os valores padrão vêm do estudo dos 99 personagens do [mugen-assets](https://github.com/juninmd/mugen-assets) (`references/corpus-mugen-assets.md` na skill): normais leves com 4/3/9 ticks de início, ativo e recuperação, fortes com 8/5/16, supers com uma barra e o ultimate com três.

Rode `node scripts/umf2-migrate.mjs assets/chars` depois do `build`, e então os testes de [Criar um personagem](Criar-um-Personagem.md) e o [smoke de partida web](Smoke-Partida-Web.md).

[Criar um personagem](Criar-um-Personagem.md) · [Personagem UMF](Personagem-UMF.md) · [Importação de sprite atlas](Importacao-Sprite-Atlas.md) · [Início da wiki](Home.md)
