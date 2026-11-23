# Visão — BroadcastKit

## Problema

Fazer uma live com convidados costuma exigir combinar OBS com uma plataforma de estúdio na nuvem:
mensalidade, dependência de servidor, mídia fora do computador do apresentador e pouca autonomia para
artistas e produtores de conteúdo.

## Público

Músicos, podcasters, streamers, apresentadores e produtores independentes que querem transmitir do
próprio computador, com convidados remotos, sem mensalidade.

## O que é

- Estúdio local: compositor de cenas, mixer de áudio, mesa de corte e saída para YouTube/Twitch/OBS/vMix.
- Convidados entram pelo navegador (WebRTC P2P), sem instalar nada.
- Câmera remota por QR (celular) e gravação local.
- Link externo opcional via túnel, com link da rede local como alternativa.

## O que não é (ainda)

- Serviço de nuvem/estúdio remoto.
- SFU para dezenas de convidados, ingest de RTMP, 4K/HDR/DRM.
- Editor de vídeo completo.

## Critérios de sucesso

- A pessoa transmite com 1 convidado em menos de 10 minutos.
- Convidado conecta pela internet em > 95% das tentativas; na mesma rede, > 99%.
- Retorno ≥ 25 fps sem congelar por 10 s.
- Mudança de chamada só sobe com teste manual do dono.
