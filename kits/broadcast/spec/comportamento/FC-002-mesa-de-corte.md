# FC-002 — Mesa de corte

**ID:** FC-002
**Status:** ativo

## Comportamento

- Fontes (câmeras, tela, convidados, mídia) aparecem na barra da mesa.
- PVW mostra o que está no preview; PGM mostra o que está no ar.
- `take` troca a fonte no ar; transições: corte, dissolve e manual (T-bar).
- FTB (fade to black) escurece o programa.
- Áudio segue o palco, independente do corte de vídeo.
- Tally avisa convidados quando estão no ar ou no preview.
- O GuestView nunca mostra o próprio convidado em tela cheia.

## Critérios de aceite

- [ ] Corte, dissolve e T-bar funcionam com mouse e teclado.
- [ ] Soltar o T-bar no meio retoma a transição.
- [ ] FTB escurece programa e gráficos.
- [ ] Tally muda só quando `{pgm, pvw}` muda.
- [ ] e2e da mesa passa em 3 plataformas.

## Testes esperados

- e2e da mesa com ações reais (clique/atalho).
- Verificação de `take`/`pvw` no estado exposto pelo app.
- Verificação de áudio do programa após cada transição.
