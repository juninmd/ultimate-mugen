<div align="center">

<img src="web/icon.svg" alt="Ultimate MUGEN" width="96" height="96">

# Ultimate MUGEN

Motor de jogos de luta 2D de código aberto, escrito em Rust.<br>Jogue com o elenco original em pixel art, importe lutadores e cenários do M.U.G.E.N ou crie os seus no formato UMF.

<br>

<a href="https://juninmd.github.io/ultimate-mugen/"><img src="https://img.shields.io/badge/%E2%96%B6%20JOGAR%20ONLINE-E63946?style=for-the-badge&labelColor=1D1D2B" alt="Jogar online" height="64"></a>

<sub>Sem instalar nada. Roda no navegador, no desktop e no celular.</sub>

<br>

[![CI](https://github.com/juninmd/ultimate-mugen/actions/workflows/ci.yml/badge.svg)](https://github.com/juninmd/ultimate-mugen/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/juninmd/ultimate-mugen?display_name=tag)](https://github.com/juninmd/ultimate-mugen/releases/latest)
[![License: MIT](https://img.shields.io/github/license/juninmd/ultimate-mugen)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-wgpu-orange?logo=rust)
![Platforms](https://img.shields.io/badge/Web%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android%20%C2%B7%20iOS-444)

[**Jogar online**](https://juninmd.github.io/ultimate-mugen/) · [**Baixar**](https://github.com/juninmd/ultimate-mugen/releases/latest) · [Wiki](https://juninmd.github.io/ultimate-mugen/wiki/) · <a href="README.md">English</a>

</div>

<p align="center">
  <img src="docs/assets/readme/kfm-fight.webp" alt="Kung Fu Man vs Kung Fu Man HD em uma cidade de neon: combo de joelhada, um super art, os dois lutadores despertando e a palma final até o K.O." width="860">
  <br>
  <sub><b>Kung Fu Man vs Kung Fu Man HD</b> · o clássico lutador M.U.G.E.N da Elecbyte rodando no motor, lutando ao vivo no cenário Neo-Metrópole 2099</sub>
</p>

## Lutadores M.U.G.E.N em ação

Importe qualquer lutador M.U.G.E.N e ele mantém os golpes, efeitos e supers originais, enquanto o motor acrescenta o próprio HUD, contador de combos, faixas de super art e o despertar.

| Escolha seu lutador | Combo |
| --- | --- |
| ![Tela de seleção do Versus CPU com o Kung Fu Man em destaque e a ficha M.U.G.E.N dele](docs/assets/readme/kfm-select.webp) | ![Kung Fu Man lança o rival no ar com uma joelhada enquanto o contador marca 2 hits e 113 de dano](docs/assets/readme/kfm-combo.webp) |
| **Kung Fu Upper** | **Super art** |
| ![Kung Fu Man HD responde com um gancho ascendente e uma explosão de faíscas](docs/assets/readme/kfm-uppercut.webp) | ![A faixa de super art do Kung Fu Man entra enquanto raios estalam ao redor da palma dele](docs/assets/readme/kfm-super.webp) |
| **Despertar** | **K.O.** |
| ![Kung Fu Man HD desperta em uma coluna de luz e raios enquanto o rival, já desperto, espera](docs/assets/readme/kfm-awakening.webp) | ![Uma palma em contra-ataque fecha o round com K.O. em uma nuvem de fumaça](docs/assets/readme/kfm-ko.webp) |

<sub>Kung Fu Man e Kung Fu Man HD por Elecbyte, incluídos sob a [licença não comercial](assets/mugen/LICENSE-ELECBYTE.txt) dela. Os demais personagens de terceiros não vêm com o motor; você mesmo os importa.</sub>

## Como jogar

- **Navegador.** Abra a versão web e escolha um modo no menu principal. Para adicionar um personagem, arraste o arquivo `.zip` para a janela ou use **Importar M.U.G.E.N**.
- **Desktop.** Baixe a versão para Windows, Linux ou macOS. Você pode adicionar personagens em `mugen/chars/` e cenários em `mugen/stages/`, ou apontar `UME_MUGEN_DIR` para uma instalação existente. [Guia de instalação](docs/wiki/pt-BR/Instalacao.md)
- **Controles.** Jogue com teclado, controle ou toque. No teclado, o jogador 1 usa as setas para se mover, `Q` e `W` para socos e `A` e `S` para chutes. [Tabela de controles](#controles)

## Capturas do jogo

As capturas foram feitas no próprio jogo, nas versões para desktop e navegador.

| Seleção de lutadores | Seleção de arenas |
| --- | --- |
| ![Elenco de lutadores com retrato e ficha do personagem selecionado](docs/assets/readme/fighter-select.webp) | ![Seleção de arenas com prévia do cenário](docs/assets/readme/arena-select.webp) |

![A aura da forma final de Bruno ilumina o dojo enquanto Kaito bloqueia um golpe](docs/assets/readme/gameplay.webp)

![Luta do modo História com o cenário e o HUD da fase](docs/assets/readme/story-mode.webp)

## Arenas e progresso diário

| Arena do Poder: até 100 inimigos de uma vez | Arena do Poder: 3 times rivais |
| --- | --- |
| ![Kaito sozinho contra uma multidão no mapa Reino do Vazio, com a lista de quem saiu](docs/assets/readme/power-arena.webp) | ![Dois times inimigos, vermelho e verde, lutam entre si ao lado do time do jogador](docs/assets/readme/power-arena-teams.webp) |
| **Modo Boss: um time de 20 contra um chefe** | **Desafios do dia e nível dos lutadores** |
| ![Um time de lutadores cerca o chefe enfurecido no mapa Santuário do Eclipse](docs/assets/readme/boss-mode.webp) | ![A aba Desafios da Ficha do Jogador com os três desafios de hoje e o XP de cada um](docs/assets/readme/daily-challenges.webp) |

## Modos de jogo e criação

- **Partidas e treino.** Arcade, Versus CPU, 2 Jogadores, Treino, CPU vs CPU, Sobrevivência, Torre, Arena do Poder (até 100 inimigos de uma vez, 2 a 4 times rivais, regra de só vale queda), Modo Boss (até 20 contra 1) e equipes em Sequência, Paralelo e Tag. O jogo também inclui rollback online, replays, Desafios de Combo e Modo Foto. [Modos de jogo](docs/wiki/pt-BR/Modos-de-Jogo.md) · [Rede e replays](docs/wiki/pt-BR/Replays-Rede.md)
- **Progresso.** A Ficha do Jogador guarda partidas e conquistas, três desafios por dia e um nível de 1 a 30 para cada lutador. [Ficha do Jogador](docs/wiki/pt-BR/Configuracao.md#ficha-do-jogador-player-cardjson)
- **História.** Avance por cinco fases com rolagem lateral, ondas de inimigos, chefes, objetos quebráveis e rodadas bônus. Cada lutador nativo tem seu próprio epílogo. [Modo História](docs/wiki/Story-Mode.md)
- **Conteúdo da comunidade.** Importe lutadores e cenários M.U.G.E.N e use o Mercado GitHub para instalar personagens, cenários e músicas de repositórios públicos. [Importação](docs/wiki/MUGEN-Content.md) · [Mercado GitHub](docs/wiki/pt-BR/Mercado.md)
- **Criação de lutadores.** O UMF define golpes, animações, passivas e transformações em JSON e usa sprites PNG. O conversor `mugen2umf` oferece CLI, servidor MCP e verificações de paridade com o personagem de origem. [Guia UMF](docs/wiki/pt-BR/Personagem-UMF.md)

## Compilar do código-fonte

Instale a [versão estável do Rust](https://rustup.rs/) para compilar o projeto. No Debian ou Ubuntu, instale primeiro as dependências do sistema.

```bash
sudo apt-get install -y pkg-config libudev-dev libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev
```

```bash
git clone https://github.com/juninmd/ultimate-mugen
cd ultimate-mugen
cargo run --release
```

Isso compila o jogo com o Kung Fu Man e os personagens M.U.G.E.N que você adicionar. Os lutadores originais já vêm nas [versões prontas](https://github.com/juninmd/ultimate-mugen/releases/latest) e na versão web; para jogar lá só com os seus personagens, ligue **Ajustes › Jogabilidade › Só personagens M.U.G.E.N**. Veja [Pacote de conteúdo](docs/wiki/pt-BR/Pacote-de-Conteudo.md).

<details>
<summary><b>Outros alvos de build e flags</b></summary>

```bash
cargo run --release -- --4k             # janela 3840×2160 (ou --res 2560x1440, --fullscreen)
cargo run --release -- --touch          # controles de toque na tela
cargo run --release -- --mute           # inicia sem áudio
cargo run --release -- --shots out/     # tour automático que salva capturas
cargo test --workspace --release
```

**Web / PWA**

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version "$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/"/,"",$3); print $3}' Cargo.lock)"
./scripts/build-web.sh
python3 -m http.server -d web/dist 8080
```

**Android**

```bash
cargo install cargo-apk --version 0.9.6 --locked
cargo apk build -p ultimate-mugen --lib --release --target aarch64-linux-android
```

**iOS.** `cargo install cargo-bundle` e depois `cargo bundle --release --target aarch64-apple-ios` no macOS com Xcode.

</details>

---

## Controles

Teclado, vários controles e toque funcionam ao mesmo tempo. As listas de golpes mostram a tecla ou botão real do dispositivo em uso.

<details>
<summary><b>Tabela completa de controles</b></summary>

| Ação | Teclado (P1) | Teclado (P2) | DualShock 4 / DualSense / XInput | Toque |
|---|---|---|---|---|
| **Mover / Pular / Agachar** | Setas | `I` `K` `J` `L` | D-Pad ou analógico esquerdo | Analógico virtual |
| **Soco fraco** | `Q` | Numpad `4` | `□` / `X` | **LP** |
| **Soco forte** | `W` | Numpad `5` | `△` / `Y` | **HP** |
| **Soco extra (Z)** | `E` | Numpad `6` | — | — |
| **Chute fraco** | `A` | Numpad `1` | `✕` / `A` | **LK** |
| **Chute forte** | `S` | Numpad `2` | `○` / `B` | **HK** |
| **Chute extra (C)** | `D` | Numpad `3` | — | — |
| **Especiais rápidos** | `V`, `B`, `N` | Numpad `7`, `8`, `9` | — | **ESPECIAL**, **SUPER** |
| **Atalhos de golpe** (ligue no menu de pausa) | `1`, `2`, `3`, `4` | — | `L1`, `L2`, `R1`, `R2` | — |
| **Transformação** | `T` | Numpad `0` | `L3` + `R3` / `SELECT` | — |
| **Carregar ki** | `R` | Numpad `.` | `R3` (sozinho) | — |
| **Pausa / Hitboxes** | `Esc` / `Enter` / `F2` | `Esc` / `Enter` / `F2` | `OPTIONS` / `START` | `❚❚` |
| **Tela cheia / FPS** | `F11` / `F3` | — | — | — |
| **Trocar lutador (time paralelo)** | `Tab` | — | — | — |

DualShock 4 e DualSense usam relatórios HID nativos por USB e Bluetooth: vibração proporcional a golpes, defesas, supers e KOs, e lightbar azul para o P1, vermelha para o P2 e piscando em branco durante um super.

</details>

---

## Arquitetura

A simulação determinística roda a 60 Hz e alimenta os replays e o rollback. O workspace Rust mantém cada responsabilidade em sua própria crate:

| Caminho | Responsabilidade |
| --- | --- |
| `crates/formats` | Parsers M.U.G.E.N (INI, SFF, AIR, SND, ACT, PCX, PNG, cenários) e o VFS |
| `crates/engine` | Máquina de estados, triggers, controllers, HitDef, regras da luta e passivas |
| `crates/native` | Compilador UMF JSON, kits, habilidades, elementos e efeitos |
| `crates/content` | Elenco e cenários nativos embutidos ou relocados com `UME_CONTENT_ROOT` |
| `crates/netplay` | Rollback GGRS, checksums de estado e formato de replay |
| `crates/render` | Atlas de sprites/paletas em wgpu, PalFx e pós-processamento |
| `crates/shell` | Janela, superfície, entrada, saída de áudio, controle de ritmo e API `quad` |
| `crates/market` | Listagem do mercado GitHub, pacotes e limites de segurança |
| `crates/charforge`, `crates/devtools`, `crates/model3d` | Forja de lutadores, CLI `ume-tools` e lutadores 3D |
| `src/` | Telas do app, HUD, cenários, VFX, mixagem de áudio, configurações e registro |
| `web/`, `server/signaling/` | Shell PWA, controle virtual, service worker e worker de sinalização WebRTC |
| `tools/mugen2umf/` | Conversor M.U.G.E.N para UMF (CLI e servidor MCP) |

O mesmo motor de combate executa lutadores M.U.G.E.N e UMF em uma única partida. O renderizador consulta a paleta na GPU para desenhar sprites indexados. [Arquitetura da engine](docs/wiki/pt-BR/Engine.md) · [Visão de arquitetura](docs/wiki/pt-BR/Arquitetura.md) · [Decisões de compatibilidade](docs/wiki/pt-BR/Decisoes-de-Compatibilidade.md)

## Desempenho

A decodificação de sprites acontece em paralelo no desktop. No navegador, a importação de ZIP distribui o trabalho entre quadros para manter o progresso visível e permitir o cancelamento. Os testes da engine verificam que a simulação roda sem alocações por tick. [Desempenho na wiki](docs/wiki/pt-BR/Desempenho.md)

```bash
cargo run --release -p ume-engine --example mugen_load_bench
cargo test -p ume-engine --release --test it tick_alloc::
```

## 📚 Documentação

- **[Site da wiki](https://juninmd.github.io/ultimate-mugen/wiki/pt-BR/Home.html)** ([fontes](docs/wiki/pt-BR/Home.md)) · [Guia de contribuição](CONTRIBUTING.pt-BR.md) · [Arquitetura](docs/wiki/pt-BR/Arquitetura.md): instalação, configuração, personagens UMF, scripts CNS, cenários e desempenho.
- [Roadmap](docs/ROADMAP.pt-BR.md) · [Recursos AAA](docs/AAA_FEATURES.md) · [Elenco](docs/ROSTER.md) · [Pesquisa](docs/PESQUISA.md)

---

## 🤝 Como contribuir

Contribuições são bem-vindas. Antes de abrir um PR:

```bash
cargo check --workspace --locked
cargo test --workspace --release
node --test scripts/*.test.mjs scripts/web/*.test.mjs
node scripts/file-size.mjs
node scripts/crate-boundaries.mjs
```

Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `perf:` …), pois eles geram os releases automáticos. Código, commits e docs são em inglês; o português fica em `*.pt-BR.md` e `docs/wiki/pt-BR/`.

<details>
<summary><b>Releases e verificação de atualização</b></summary>

A tag git é a fonte da verdade da versão. Quando o workflow `Release` é disparado, ele calcula o bump a partir dos commits (`feat` → minor, `fix`/`perf` → patch), compila Linux, Windows e macOS, sobe os pacotes com `latest.json` e `SHA256SUMS.txt`, verifica o draft e publica.

O jogo no desktop lê o `latest.json` em segundo plano (só HTTPS, silencioso offline) e mostra um painel com a versão instalada e a disponível. Nada é baixado nem executado até você aceitar "Atualizar agora"; "Agora não" mantém a versão atual até o próximo boot. Desative a pergunta com `--no-auto-update` / `UME_NO_AUTO_UPDATE=1` ou a checagem inteira com `--no-update-check` / `UME_NO_UPDATE_CHECK=1`.

</details>

---

## 🙏 Agradecimentos

Obrigado à equipe do [Ikemen GO](https://github.com/ikemen-engine/Ikemen-GO) e à Elecbyte, criadora do M.U.G.E.N, pela inspiração.

## 📄 Licença

O Ultimate MUGEN é distribuído sob a [Licença MIT](LICENSE). As fontes incluídas (*Russo One*, *Rajdhani*) usam a SIL Open Font License.

Personagens de terceiros protegidos por direitos autorais **não são incluídos nem distribuídos** com o motor. O Ultimate MUGEN carrega conteúdo M.U.G.E.N importado pelos próprios usuários.
