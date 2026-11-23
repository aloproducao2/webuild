# Como funciona — BroadcastKit

## Em uma frase

O host compõe o programa no próprio computador, recebe convidados por WebRTC P2P e transmite para os
destinos escolhidos (RTMP/SRT); nada de mídia passa por servidor.

## Topologia

```text
convidado A ──WebRTC──┐                      ┌─ fontes: câmera, tela, mic, mídia, câmera remota
convidado B ──WebRTC──┼──► host (local) ─────┼─ compositor: cenas, camadas, layouts
câmera remota ─WebRTC─┤   (sinalização WS)   ├─ mixer: áudio separado do vídeo
(navegador)           │                      ├─ mesa: PVW/PGM, corte, dissolve, T-bar, FTB, tally
mic/câmera local ─────┘                      ├─ encoder FFmpeg ─► RTMP/SRT (destinos)
                                             ├─ gravações, replay, legenda (worker separado)
                                             └─ retorno por convidado (960×540@30)
```

- **Estrela P2P, sem SFU:** cada convidado tem um `RTCPeerConnection` com o host.
- **Negociação perfeita:** host *impolite*, convidado *polite*.
- **Retorno:** cada convidado vê o programa (1 canvas + 1 encoder por convidado no host).
- **Câmera remota:** entra por QR como convidado que só envia.
- **Sinalização:** WebSocket no servidor local; página/sinalização podem passar por túnel.

## Mapa rápido

| Área | Papel | Contrato |
|---|---|---|
| `sources` | câmera, tela, mic, arquivos, câmera remota | `Source { id, kind, tracks }` |
| `compositor` | cenas, camadas, layouts, transições | `Scene`, `Layer`, `render(frame)` |
| `switcher` | PVW/PGM, corte/dissolve/T-bar, FTB, tally | `take`, `preview`, `transition(kind, ms)` |
| `mixer` | mixagem, mix-minus, track do programa | `AudioMixer.programTrack` |
| `room` | convidados P2P, retorno, câmera remota | `Peer` (perfect negotiation), `GuestView` |
| `network` | ICE/STUN/TURN, túnel, link LAN | `iceCandidates`, `turn`, `tunnel` |
| `outputs` | RTMP/SRT/WebRTC, gravação, replay | `Output { url, format }` |
| `captions` | legenda em worker separado | `CaptionStream` |
| `control` | WebSocket de controle, tally | mensagens `control` |
| `explain` | telemetria do pipeline | `PipelineState` |

## Rede

- ICE: STUN → TURN do usuário → TURN oficial (credenciais temporárias) → relay público de reserva.
- TURN só para mídia; página e sinalização passam pelo túnel (Cloudflare → localhost.run).
- Mesma rede pode exigir link LAN por causa de hairpin NAT.
- SDP sem ajustes exóticos; evitar mudanças frequentes de `scaleResolutionDownBy` (reinicia encoder).

## Mesa de corte

- PVW/PGM separados; `transition` antes de trocar `take`.
- T-bar = `transition('manual')` + `setMix(p)`; soltou → `resumeMix(ms)`; FTB = `setBlack(on)`.
- Áudio segue o palco, não o corte.
- GuestView nunca mostra o próprio convidado em tela cheia.

## Testes e2e

- Navegador real via CDP com devices falsos.
- 10 s de fluidez, retorno ≥ 25 fps, zero congelamentos, SDP sem `x-google-min-bitrate`.
- TURN forçado (`relay`) e túnel real.
- Mesa com mouse/atalho: corte, dissolve, T-bar, FTB, tally.
- `Page.bringToFront` antes de medir animação.
- Mudança em chamada/vídeo: teste manual do dono (G7) bloqueia o merge.

## Onde mexer para...

- **adicionar um layout de cena:** `compositor` + spec de layout + teste de composição.
- **mudar a qualidade do retorno:** `room`/`GuestView` + e2e de fps + teste manual.
- **adicionar destino de transmissão:** `outputs` + teste de comando/ffmpeg + doc de licença.
- **trocar a sinalização:** `control` + servidor local + espelhar no cliente.

## Fora de escopo (até decisão explícita)

SFU/multihost, ingest RTMP, 4K/HDR/DRM, composição na nuvem. Mantenha o caso "host + convidados".
