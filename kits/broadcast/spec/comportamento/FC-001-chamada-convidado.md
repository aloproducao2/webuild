# FC-001 — Chamada com convidado

**ID:** FC-001
**Status:** ativo

## Comportamento

- O host gera um link de convite; o convidado abre no navegador e entra na sala.
- A conexão é P2P (WebRTC) entre convidado e host; o servidor local só troca sinalização.
- Negociação: host *impolite*, convidado *polite*.
- O host envia ao convidado um retorno do programa (960×540 a 30 fps).
- O convidado envia câmera e microfone; controle de mudo é refletido no tally.
- Se a conexão cair, tenta reconectar sem derrubar a live.

## Critérios de aceite

- [ ] Convidado entra e aparece no host em ≤ 10 s na mesma rede.
- [ ] Áudio e vídeo fluem nos dois sentidos por 10 s sem congelar.
- [ ] Retorno fica em ≥ 25 fps.
- [ ] Reconexão recupera a chamada sozinha.
- [ ] Teste manual do dono em qualquer mudança de SDP/bitrate/rede (`manual = ["broadcast/chamada"]`).

## Testes esperados

- e2e com navegador real via CDP e devices falsos.
- SDP não contém `x-google-min-bitrate`.
- Teste de TURN forçado (`relay`).
- Teste de túnel (link externo) e link LAN.
