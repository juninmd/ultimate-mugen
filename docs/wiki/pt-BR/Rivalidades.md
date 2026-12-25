# Rivalidades

[English](../Rivalries.md)

Um lutador nativo pode declarar `rivals` no JSON, com o id do oponente como chave. Cada entrada pode trocar a fala do início do round e dar um pequeno bônus de ataque naquele confronto.

- `intro`: fala de quem começa, no lugar da `intro` genérica.
- `taunt`: resposta, no lugar da `taunt` genérica.
- `attack`: multiplicador de ataque só contra aquele oponente, limitado a 0,9 até 1,15.

O bônus multiplica o ataque depois dos passivos e respeita o teto global de [Passivos](../Passives.md). Lutadores sem `rivals` agem como antes.

Pares atuais, baseados na [Lore](../Lore.md): Kaito e Akio, Suzume contra Oboro, Sylene contra Valdric e Kaname, Bruno e Marlow contra Valdric, Shion contra Garan.

## O que um lutador é do outro

`kind` diz a relação: `rival` (padrão), `enemy` (inimigo), `family` (família), `friend` (amigo), `mentor` (mestre e aluno), `teammate` (companheiro de time) ou `love`. Aparece como selo na tela de versus e ao lado de cada nome na ficha do personagem.

`translations` guarda as mesmas duas falas em outras línguas. `intro` e `taunt` ficam em inglês, então uma versão antiga do jogo ainda fala alguma coisa.

# Falas

`speech` dá ao lutador as falas dele, nativo ou convertido do M.U.G.E.N. Cada fala é um texto por língua (`en`, `pt`, `es`); o inglês cobre a que faltar. O exemplo em JSON está na [página em inglês](../Rivalries.md).

| Chave | Quando é dita | Qual fala |
| --- | --- | --- |
| `intro`, `taunt` | Balões no começo do primeiro round, se `rivals` não tiver fala para aquele oponente. `taunt` também sai na provocação. | Uma por luta |
| `transform` | Ao entrar numa transformação | A enésima fala para a enésima forma |
| `lowLife` | Uma vez por luta, com 30% de vida | A primeira |
| `win` | Tela de resultados, no lugar de `winQuote` | Uma por luta |

`profile.motive` conta por que o lutador entrou no torneio. A faixa da tela de seleção alterna o motivo com a biografia, e a ficha mostra o motivo, as formas e as relações.

As falas nunca mexem na simulação: replays e partidas online continuam idênticos.
