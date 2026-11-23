# FC-003 — Transmissão e gravação

**ID:** FC-003
**Status:** ativo

## Comportamento

- O programa composto é codificado pelo FFmpeg e enviado ao destino escolhido (RTMP/SRT).
- O destino pode ser YouTube, Twitch, servidor próprio, OBS/vMix ou "só gravar".
- A gravação local salva o programa em arquivo, sem depender da transmissão.
- A legenda roda em worker separado e pode ser ligada/desligada durante a live.
- O status (bitrate, fps, perda, tempo no ar) aparece no painel.

## Critérios de aceite

- [ ] Transmissão inicia e para sem derrubar o app.
- [ ] Gravação gera arquivo reproduzível ao final.
- [ ] Se o worker de legenda cair, vídeo/áudio continuam.
- [ ] Destino inválido mostra erro claro e não trava o estúdio.
- [ ] Painel "Como funciona" reflete o estado real.

## Testes esperados

- e2e com destino local de teste (servidor RTMP fake) ou gravação.
- Verificação de arquivo gerado (duração, faixa de áudio, tamanho > 0).
- Teste de worker de legenda morto.
- Teste manual de transmissão real antes de release.
