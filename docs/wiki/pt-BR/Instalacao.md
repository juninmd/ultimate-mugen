# Instalação e execução

## Baixar pronto

Baixe o arquivo da sua plataforma na página de [Releases](https://github.com/juninmd/ultimate-mugen/releases), descompacte e rode `ultimate-mugen` (Windows: `ultimate-mugen.exe` ou `run.bat`). A versão desktop confere a release mais nova por HTTPS e pergunta antes de baixar e instalar; veja [Atualização automática](Atualizacao-Automatica.md). Esconda a pergunta com `--no-auto-update` / `UME_NO_AUTO_UPDATE=1` ou nem verifique com `--no-update-check` / `UME_NO_UPDATE_CHECK=1`.

## Compilar

Pré-requisito: Rust estável ([rustup.rs](https://rustup.rs)).

Linux (Debian/Ubuntu):

```bash
sudo apt-get install -y pkg-config libudev-dev libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev
```

| Alvo | Comando |
|---|---|
| Lutadores originais | `node scripts/fetch-fighters.mjs` (Node 20+; precisa de acesso ao repositório privado dos lutadores, e sem eles o build é só M.U.G.E.N, veja [Pacote de conteúdo](Pacote-de-Conteudo.md)) |
| Desktop | `cargo run --release` |
| Testes | `cargo test --workspace --release` |
| Web (PWA) | `rustup target add wasm32-unknown-unknown` e `./scripts/build-web.sh`, depois `python3 -m http.server -d web/dist 8080` |
| Android | `cargo install cargo-apk --version 0.9.6 --locked` e `cargo apk build -p ultimate-mugen --lib --release --target aarch64-linux-android` |
| iOS | `cargo install cargo-bundle` e `cargo bundle --release --target aarch64-apple-ios` (macOS + Xcode) |

## Estrutura de pastas ao lado do executável

```
ultimate-mugen(.exe)
ultimate-mugen.cfg        configurações salvas pelo menu
mugen/
  chars/<nome>/<nome>.def personagens M.U.G.E.N
  stages/<nome>.def       cenários M.U.G.E.N
  <qualquer>.zip          pacotes zipados (personagens ou cenários)
```

A pasta `mugen/` é procurada, nesta ordem: em `UME_MUGEN_DIR`, no diretório atual, ao lado do executável e dois níveis acima dele.
