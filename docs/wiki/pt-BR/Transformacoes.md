# Transformações

Aperte o botão de transformação (`T`) com energia suficiente, no chão e com controle. Cada lutador original responde com a própria transformação: o elemento decide a aura, a erupção, as partículas, o som e um pequeno bônus; o símbolo atrás do corpo é só daquele lutador.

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
| Suzume Kagerou | Sombra | lótus se abrindo | Lótus da Noite (Parcial), Sombra Carmesim (Corpo Todo), Metamorfose: Oboro |
| Sylene Vashti | Gelo | floco de neve gigante e tiara de gelo | Rainha do Inverno, Frozen Queen |
| VX-9 Volta | Raio | anéis de reator | Sobrecarga, Overclocked Core |
| Valdric Morn | Luz | coroa flutuante e raios de sol | Dominância Escarlate, Imperial Ascension |

A última forma da Suzume vira o Oboro, por isso usa o eclipse dele. Personagens importados do M.U.G.E.N sem esses dados continuam com o [Potencial Liberado](Potencial-Liberado.md).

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
