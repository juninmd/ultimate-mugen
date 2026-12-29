# Cenas de técnica

Algumas técnicas são conhecidas pelo nome antes de acertar. Quando um lutador usa uma delas, ou faz uma das transformações conhecidas, a luta espera cerca de dois segundos e uma cena em tela cheia toca com os sprites do próprio lutador.

| Cena | Reconhecida por nomes como |
|---|---|
| Clones da sombra | `Kage Bunshin`, `Multi Shadow Clone Jutsu` |
| Kamehameha | `Kamehameha`; com `x10` no nome o raio fica vermelho |
| Expansão Infinita | `Infinite Void`, `Expansão Infinita`, `Domain Expansion` (outros domínios com nome próprio ficam de fora) |
| Genki Dama | `Genki Dama`, `Spirit Bomb` |
| Leigun | `Rei Gun`, `Leigun`, `Spirit Gun` |
| Makankosappo | `Makankosappo`, `Special Beam Cannon` |
| Sacrifício | `Final Explosion`, `Explosão Final`, `Autodestruição` |
| Transformações | `Super Saiyan` (1 a 4, God, Blue), `Instinto Superior`, `Ego Superior`, `Majin ...` |

O nome vem da lista de golpes (golpes que custam pelo menos 500 ou drenam barra), dos rótulos dos `ChangeState` do `Statedef -1` e do nome da forma. Um lutador importado do M.U.G.E.N ganha a cena sem nenhuma mudança. Acentos, espaços e hífens não importam.

## Regras

- Uma cena por técnica, por lutador, por round. O segundo uso no mesmo round vai direto para o golpe.
- Só em lutas um contra um. Com três ou mais lutadores nada para.
- Nunca em luta online, e nunca para lutadores feitos de modelo 3D, que não têm sprites.
- Apertar confirmar ou voltar fecha a cena depois dos primeiros 0,6 segundo.
- A cena é só apresentação: a simulação espera, então replays e resultados não mudam.
- **Reduzir flashes** enfraquece o clarão e tira as telas brancas. **Reduzir tremor** e **Reduzir movimento** param o tremor da câmera.

## Como desligar

**Configurações › Acessibilidade › Cenas de técnica**, salvo no `tweaks.toml`:

```toml
[accessibility]
technique_scenes = false
```

## Código e capturas

`src/fight/vfx/technique.rs` decide quando a cena toca, `technique/naming.rs` conhece os nomes, `technique/stage.rs` guarda durações e sons, e cada cena tem seu arquivo. `src/session/scene_hold.rs` segura a simulação.

`UME_TOUR=scenes ultimate-mugen --shots <pasta>` filma todas as cenas. `UME_SCENES=wave,golden` restringe, `UME_EVERY` define os quadros entre as imagens e `UME_HERO` escolhe o lutador. `UME_OWN=1` toca as técnicas e as formas do próprio lutador, e `UME_OWN=forms` só as formas.
