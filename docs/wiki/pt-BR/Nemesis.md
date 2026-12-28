# Nêmesis

[English](../Nemesis.md)

No Arcade e na História, quem derrota você não vai embora. Ganha um nome para lembrar, uma cicatriz e um golpe novo, e volta sem aviso mais adiante, lembrando de como a última luta acabou. Perder de novo deixa o rival mais forte. Vencer fecha a conta com uma página de quadrinho.

| Momento | O que aparece |
|---|---|
| Você perde | a página *Nasce um nêmesis*: retrato com a cicatriz, o nocaute que criou o rival, o golpe que ele aprendeu e como escapar |
| Arcade, duas ou três lutas depois | o nêmesis fura a fila: a página *Emboscada!* abre antes da tela de versus, e essa é a próxima luta. Se ele ainda tinha um degrau pela frente, chega mais cedo; se não, a escada ganha um a mais. Ele nunca entra depois do chefe final. Se a campanha acabou antes, ele espera em um dos três primeiros degraus depois da luta de abertura da próxima |
| História, algumas ondas depois | ele chega junto com uma onda comum, nunca a de abertura nem a do chefe, com nome e barra de vida em cima da cabeça |
| Você vence | a página *Vingança!*, feita com o nocaute que você acabou de dar |

A revanche oferecida logo depois da derrota é a mesma luta de novo: o nêmesis cresce uma vez por encontro, não importa quantas vezes você tente, e só mostra o que aprendeu quando voltar. Quando o nêmesis é o chefe final da campanha, ele espera no trono e leva as técnicas para aquela luta.

## O que ele lembra

Como venceu (nocaute rápido, quase sem apanhar, por um golpe, no relógio ou em luta parelha), onde, em quantos segundos, contra qual lutador e quantas vezes. As falas da emboscada saem daí. Um capanga que derrota você ganha nome próprio.

## O que ele aprende

Uma técnica por nível, até quatro; no nível 5 ele usa cada uma mais vezes. No nível 1 ele bate 10% mais forte e tem 18% a mais de vida, e cada nível depois soma 5% de ataque e 8% de vida. No Arcade ele também joga de um a três níveis de CPU acima. Toda técnica tem 48 ticks de preparação com o nome em cima do lutador, e **qualquer golpe durante a preparação interrompe**. Uma técnica nunca nocauteia: sobra no mínimo 1 de vida.

| Técnica | O que faz | Resposta |
|---|---|---|
| Rastro de Ódio | uma onda pelo chão; para os dois lados a partir do nível 4 | pular |
| Passo da Sombra | some e ataca pelas costas | virar a guarda |
| Chuva de Lâminas | lâminas caem onde você está, marcadas antes no chão | andar |
| Último Fôlego | uma vez por luta, com 30% de vida ou menos, recupera 20% e empurra todos | bater antes que termine, e ele perde a chance |

Medido nas condições do Arcade entre jogadores do computador que partem do mesmo nível de CPU, 256 lutas por linha: o rival vence 54% como lutador comum, 70% no nível 1, 75% no nível 3 e 84% no nível 5.

## Dados e código

Até oito rivais ficam em `nemesis.json`, junto dos outros salvamentos (navegador: armazenamento local). Apague o arquivo para esquecer todos. Uma entrada danificada é descartada e um arquivo danificado começa vazio. Os replays guardam a regra em `grudge_first` e `grudge_level`; replays antigos continuam iguais.

A cicatriz é tinta desenhada sobre a página. A arte do lutador nunca muda, então funciona com qualquer lutador, importado também. Lutadores 3D aparecem sem cicatriz. Cabelo ou máscara podem ficar embaixo da cicatriz, porque o lugar é calculado pela silhueta do sprite em pé.

- Regras e técnicas: `crates/engine/src/matchs/grudge.rs`, `grudge_moves.rs` (`Match::bear_grudge`, `Event::Grudge`, estado 19905 da engine); as lâminas e a onda são perigos de `crates/engine/src/stage_objects/`
- Memória, nomes e falas: `src/modes/nemesis/`
- Caçada, páginas e desenho na luta: `src/app/nemesis/` (`Cutscene` 40 a 42)
- Captura: `UME_TOUR=nemesis ultimate-mugen --shots <pasta> --res 1280x720 --mute`; `UME_NEMESIS=arcade,ambush,moves,revenge,street,faces` escolhe as partes, `UME_HERO` e `UME_FOE` os lutadores
