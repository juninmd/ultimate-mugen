# Cobertura de controllers e triggers MUGEN

O teste de cobertura está em `crates/engine/tests/mugen_coverage_matrix.rs`. Ele verifica que cada controller e trigger listado do MUGEN 1.1 tem implementação na engine, usando o mesmo teste de despacho que relata nomes não suportados ao carregar um personagem.

## Status

| Área | Nomes oficiais verificados | Implementados | Observações |
| --- | --- | --- | --- |
| Controllers de estado | 90 | 90 | Coberto por teste. |
| Triggers (forma de valor) | 92 | 92 | Coberto por teste. |
| Triggers (forma de comparação, ex.: `StateType = S`, `MoveType = A`, `AnimElem = 3`, `Command = "x"`, `Name = "..."`) | 10 | 10 | Tratados na camada de expressões, cobertos por `mugen11_triggers.rs`. Fora da lista do teste. |
| Redirecionamentos (`enemy`, `enemynear`, `partner`, `helper`, `parent`, `root`) | 6 | 6 | Cobertos por `enemy_selection.rs` e `helper_parity.rs`. |
| Extensões do Ikemen GO | muitos | a maioria | Listadas em `CNS-Scripts.md`. |

## Itens parciais conhecidos

- `DestroySelf`: `recursive` também destrói os helpers que ele criou, e `removeexplods` remove os explods que ele possui (semântica conforme a documentação do Ikemen GO).
- `Explod`: `shadow = -1` usa a sombra do cenário, `0,0,0` (o padrão) não desenha nenhuma e qualquer outro `r,g,b` desenha a sombra nessa cor. O sprite sai invertido na altura do chão; a geometria inclinada da sombra do MUGEN não é reproduzida. Explods em espaço de tela não desenham sombra.
- `Explod`: `ownpal` é armazenado, mas nenhum caminho do renderizador o lê, então não tem efeito.
- `Projectile`: `projshadow` segue a mesma regra da sombra do `Explod`. `projscreenbound` e `afterimage.*` não são lidos; a auditoria de importação os reporta como parâmetros desconhecidos.
- `PlaySnd`, `Pause`, `VarSet` e `Trans`: a verificação de parâmetros pelo teste de despacho é inconclusiva; precisam de uma revisão manual contra a documentação do MUGEN antes de afirmar cobertura total de parâmetros.
- `MakeDust`: `spacing` é respeitado (poeira a cada `spacing` ticks, padrão 1).

## Como verificar um nome novo

1. Adicione o nome à lista correspondente em `mugen_coverage_matrix.rs`.
2. Rode `cargo test -p ume-engine --test it mugen_coverage_matrix::`.
3. Se falhar, implemente o controller ou trigger e documente em `CNS-Scripts.md`.
