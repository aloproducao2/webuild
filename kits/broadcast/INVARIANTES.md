# Invariantes — BroadcastKit

Regras que nunca podem quebrar. Cada uma precisa de teste (ou teste manual documentado).

1. **Local-first:** nenhuma mídia sai para terceiros; apenas para os destinos escolhidos.
   - Teste: inspeção de conexões de saída no e2e; nenhuma chamada de mídia para domínio desconhecido.

2. **Áudio separado do vídeo:** o programa usa uma track de áudio própria; mostrar/esconder vídeo não
   altera o áudio.
   - Teste: e2e mudando layout e verificando que o áudio do programa continua.

3. **Legenda em worker separado:** se o worker de legenda cair, a live continua.
   - Teste: matar o worker e verificar que o vídeo/áudio seguem por ≥ 10 s.

4. **Sem SFU:** cada convidado fala direto com o host.
   - Teste: e2e com 2 convidados; nenhum tráfego de mídia para servidor intermediário.

5. **TURN só para mídia:** página e sinalização não dependem do TURN.
   - Teste: forçar relay e verificar que a página/sinalização continuam funcionando.

6. **Retorno limitado:** 960×540@30 por convidado (com 4+ convidados, 540p/24).
   - Teste: e2e mede fps e resolução do retorno.

7. **Mesa consistente:** transição antes de trocar o take; áudio segue o palco.
   - Teste: e2e da mesa (corte/dissolve/T-bar/FTB/tally).

8. **Uma versão só:** app = site = tag = release.
   - Teste: script de release confere as três fontes.

9. **Mudança de chamada exige teste manual do dono.**
   - Teste: `manual = ["broadcast/chamada"]` no manifesto; gate G7 bloqueia até assinatura.
