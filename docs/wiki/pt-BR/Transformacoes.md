# Transformações

Segure o botão de transformação (`T`) e escolha uma forma na roda, no chão e com controle. Cada lutador original responde com a própria transformação: o elemento decide a aura, a erupção, as partículas, o som e um pequeno bônus; o símbolo atrás do corpo é só daquele lutador.

## A roda de transformações

Segure o botão de transformação (`T`, `0` do teclado numérico, `SELECT` ou `L3` + `R3`, `DESP.` no toque) e uma roda abre ao lado do lutador com todas as formas dele e o ki que cada uma custa. A luta continua enquanto ela está aberta.

| Faça | Resultado |
|---|---|
| Segure, aponte com o direcional ou as setas e solte | Transforma na forma apontada |
| Segure e solte sem apontar | Transforma na forma mais forte que o seu ki paga (ela já começa escolhida) |
| Toque rápido | A roda fica aberta por 4 segundos: aponte e aperte `T` ou qualquer golpe para confirmar |
| Confirme a forma atual | Fecha a roda e não muda nada |

- A forma base fica embaixo e as formas seguem no sentido horário: com duas formas, esquerda, cima e direita.
- Pular direto para uma forma mais forte paga todos os degraus do caminho. Voltar para uma forma menor ou para a base é de graça.
- Uma forma que o seu ki não paga fica escura, enche conforme você carrega e mostra quanto falta. Escolhê-la não gasta nada.
- Lutadores com uma ou duas formas, ou nenhuma, também ganham o [Potencial Liberado](Potencial-Liberado.md) e a Fúria na roda.
- Não dá para atacar nem andar com a roda aberta, e levar um golpe fecha a roda. Uma escolha feita no ar acontece no pouso.
- Nas lutas em equipe com troca, `T` continua trocando de parceiro, então a roda não abre ali. A CPU continua se transformando direto.

Um lutador novo não precisa de nada a mais: a roda lê `abilities.forms` (`name`, `cost`, `awakening.color`).

### Uma forma que é outro lutador

`character` em um item de `abilities.forms` dá o id de outro lutador, e escolher essa forma transforma o seu nele pelo resto da luta: desenhos, golpes, comandos, sons, scripts e retrato passam a ser os do outro.

```json
"forms": [
  { "id": "second", "name": "Second Form", "character": "my_second_fighter", "cost": 500, "attack": 1.3, "defense": 1.1 },
  { "id": "third", "name": "Third Form", "character": "my_third_fighter", "characterForm": 1, "cost": 700, "attack": 1.6, "defense": 1.2 }
]
```

| Chave | O que faz |
|---|---|
| `character` | id de qualquer lutador UMF registrado, do mercado ou importado de um arquivo |
| `characterForm` | o número que os scripts daquele lutador leem no gatilho `Form`, para abrir uma forma dele; sem a chave vale `0` (a forma base dele) |
| `attack`, `defense` | multiplicam a força do outro lutador; substituem os valores das formas anteriores em vez de somar |

- Vida, ki, posição e a roda ficam. Variáveis, helpers, explods, paletas e qualquer outro rastro dos scripts antigos saem, então o corpo novo começa como se tivesse acabado de entrar na luta.
- A roda é sempre a do lutador que você escolheu. As formas e ligações do outro lutador não entram nela.
- Uma ligação com um lutador que não está instalado sai da roda, junto com a fala dela em `speech.transform`, e volta quando ele é instalado.
- `node scripts/web/linked-form-smoke.js web/dist <id> <pacote dele> <pacote de cada forma...>` joga 1, 2 ou 7 ligações no navegador, e `WEB_SMOKE_SHOTS=<pasta>` guarda as imagens.
- As ligações podem dar a volta. Lutadores ligados ao mesmo lutador dividem uma única cópia dos desenhos dele, carregada com a luta.

## Os elementos

| Elemento | Aura | Bônus por forma |
|---|---|---|
| Fogo | línguas de chama e pilar de fogo | ataque +5% |
| Gelo | cristais crescendo do chão | dano recebido 6% menor |
| Raio | raios do céu e arcos no chão | a energia recarrega sozinha |
| Água | espiral subindo e bolhas | a vida recupera devagar |
| Terra | pilares de rocha e pedras flutuando | metade do dano extra que um lutador transformado toma sem defender |
| Vento | fitas de redemoinho | velocidade +5% |
| Sombra | coluna escura e manto rasgado | 4% do dano causado volta como vida |
| Luz | coluna de luz e raios | ataque e defesa +3% |

O bônus soma com o que cada forma já dá, só vale enquanto o lutador está transformado e para de crescer na terceira forma.

## Os lutadores

| Lutador | Elemento | Símbolo | Formas |
|---|---|---|---|
| Akio Hoshi | Fogo | estrela de cinco pontas | Luz Estelar, Ascended Starlight |
| Black Widow | Raio | ampulheta vermelha com pernas de aranha | Viúva Letal |
| Bruno "Bulldozer" Volk | Terra | cordas de ringue e placa de campeão | Fúria do Ringue, Titan Mode |
| Captain Marlow Reyes | Água | leme de navio | Capitão Tempestade, Sea Captain |
| Daichi Ginrou | Terra | cabeça de lobo espiritual | Instinto Lupino, Silver Beast |
| Garan the Ashen Oni | Sombra | máscara de oni com chifres | Oni Desperto, Unsealed Oni |
| Goku SSJ4 | Fogo, depois Luz | chama de ki em gota, depois macaco gigante prateado e lua | Limit Breaker, depois Super Saiyajin 5 (cabelo e pelo prateados) |
| Goku SSJ4 Vision | Luz | macaco gigante dourado e lua | Lua Dourada |
| Haruki Sumi | Sombra | círculo de selamento com talismãs | Fúria Contida, Chapter Master |
| Ichigo Kurosaki | Sombra | luas crescentes e chifres de hollow | Hollow Total |
| Jin Kazaguruma | Vento | cata-ventos girando | Tufão, Gale Sovereign |
| Kaito Arashi | Vento | ciclone com olho da tempestade | Olho da Tempestade, Typhoon Eye |
| Kaname Fuyutsuki | Gelo | lâminas de gelo sob uma lua pálida | Lâmina Espiritual, Eternal Winter |
| Kuchiki Byakuya | Vento | leque de lâminas com pétalas | Bankai: Mil Pétalas da Sombra, Shukei: Hakuteiken (Imperador Branco) |
| Lian Feng | Vento | dragão enrolado no lutador | Dragão de Jade, Phoenix Lantern |
| Mikazuki Oboro | Sombra | sol negro com coroa | Véu Desperto, Eclipse Absoluto, Eclipse Primordial |
| Shion Kurogane | Sombra | lua cheia | Lua Cheia, Black Moon |
| Suzume Kagerou | Sombra | lótus se abrindo | Lótus da Noite (Parcial), Sombra Carmesim (Corpo Todo), Lótus Espectral |
| Sylene Vashti | Gelo | floco de neve gigante e tiara de gelo | Rainha do Inverno, Frozen Queen |
| VX-9 Volta | Raio | anéis de reator | Sobrecarga, Overclocked Core |
| Valdric Morn | Luz | coroa flutuante e raios de sol | Dominância Escarlate, Imperial Ascension |

Personagens importados do M.U.G.E.N sem esses dados continuam com o [Potencial Liberado](Potencial-Liberado.md).

![Todas as primeiras formas](https://raw.githubusercontent.com/juninmd/ultimate-mugen/master/docs/evidence/awakenings/all-fighters.jpg)

## Para criadores

Adicione `awakening` ao JSON do lutador, ou dentro de um item de `abilities.forms` para mudar só aquela forma:

```json
"awakening": { "element": "fire", "emblem": "star", "color": "#ff3b1f", "accent": "#ffd84a" }
```

| Chave | Padrão |
|---|---|
| `element` | `profile.element`; `ki` conta como luz e `dark` como sombra |
| `emblem` | nenhum: só a aura do elemento é desenhada |
| `color` | a `color` do lutador |
| `accent` | branco |

Um lutador sem elemento nenhum mantém as chamas genéricas antigas e não ganha bônus. Os nomes aceitos estão em `docs/schema/umf-2.schema.json`.

Código: `crates/engine/src/awakening.rs` (visual e bônus), `crates/native/src/awakening.rs` (JSON), `src/fight/vfx/awakening/` (desenho), `src/sound/audio/aura_sfx.rs` (sons). Testes: `crates/engine/tests/awakening_look.rs`. Para capturar todos os lutadores e formas use `UME_TOUR=awakening ultimate-mugen --shots <pasta>`; `UME_CHARS` e `UME_STAGE` restringem.
