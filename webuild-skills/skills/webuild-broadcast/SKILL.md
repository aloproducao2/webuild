---
name: webuild-broadcast
description: Conhecimento de arquitetura para construir ou evoluir estúdio de live local-first no webuild (BroadcastKit): WebRTC P2P host↔convidado, compositor de cenas, mesa de corte PVW/PGM, saída RTMP via FFmpeg, TURN, túnel, retorno de convidado, legenda em worker. Use ao mexer em chamada, vídeo, áudio, cenas, transmissão ou link de convidado.
license: AGPL-3.0-only
version: 0.1.0
---

# webuild broadcast — estúdio de live local-first

Arquitetura herdada do CastDeck, validada em produção. O host é o computador do apresentador; nada de
mídia passa por servidor. O servidor local só faz API e sinalização.

## Topologia (invariante)

```
convidado A ──WebRTC──┐                      ┌─ fontes: câmera, tela, mic, mídia, câmera remota
convidado B ──WebRTC──┼──► host (local) ─────┼─ compositor: cenas, camadas, layouts
câmera remota ─WebRTC─┤   (sinalização WS)   ├─ mixer: áudio separado do vídeo
(navegador)           │                      ├─ mesa: PVW/PGM, corte, dissolve, T-bar, FTB, tally
mic/câmera local ─────┘                      ├─ encoder FFmpeg ─► RTMP/SRT (destinos)
                                             ├─ gravações, replay, legenda (worker separado)
                                             └─ retorno por convidado (960×540@30)
```

- **Estrela P2P**: cada convidado tem um `RTCPeerConnection` com o host. **Não há SFU.**
- **Negociação perfeita**: host é *impolite*, convidado é *polite*; evita glare de ofertas.
- **Retorno por convidado**: cada convidado vê o programa. Custa 1 canvas + 1 encoder no host. Teto
  seguro: 960×540 a 30 fps (mais que isso derruba a CPU com vários convidados).
- **Câmera remota por QR**: entra como convidado que **só envia**; não recebe retorno.
- **Tally**: `control` leva `{pgm, pvw}`; só envia quando muda.

## Rede (invariante)

- **ICE**: STUN → TURN do usuário → TURN oficial (credenciais com TTL) → relay público de reserva.
- **TURN só para mídia**; página e sinalização passam por túnel.
- **Túnel**: Cloudflare por padrão, `localhost.run` como reserva. Não validar URL nova pelo DNS do
  sistema logo que aparece (cache negativo derruba o túnel); testar direto na borda.
- **Mesma rede**: convidado no mesmo Wi-Fi pode não conectar pelo link externo (hairpin NAT). Ofereça o
  link da rede local explicitamente.
- **SDP**: evite ajustes exóticos de bitrate; mudanças de `scaleResolutionDownBy` reiniciam o encoder.
  Meça com um convidado real em outra rede — teste na mesma máquina não mostra problema de rede.

## Mesa de corte (invariante)

- **PVW/PGM**: preview e programa separados; `take` decide o que está no ar.
- **Transições**: chame `transition` **antes** de trocar o `take`; T-bar = `transition('manual')` +
  `setMix(p)`; soltou no meio → `resumeMix(ms)`; FTB = `setBlack(on)`.
- **Áudio segue o palco**, não o corte (`airKeys()`).
- **GuestView nunca mostra o próprio convidado em tela cheia.**

## Invariantes do projeto

1. **Local-first:** mídia não sai para terceiros; só para os destinos escolhidos.
2. **Áudio separado do vídeo:** o programa usa a track de áudio; visibilidade de vídeo não mexe nela.
3. **Legenda em worker separado:** se o worker cair, a live continua.
4. **Sem SFU** (até decisão explícita de arquitetura).
5. **Uma versão só:** app = site = tag = release.

## Testes que valem (e2e de broadcast)

- Navegador real via CDP com `--use-fake-device-for-media-stream` (sem hardware no runner).
- 10 s de fluidez nos dois sentidos; retorno ≥ 25 fps; zero congelamentos.
- SDP sem `x-google-min-bitrate`.
- **TURN forçado** (`relay`) para provar o fallback.
- **Túnel** em rodadas reais, sem validar por DNS do sistema.
- **Mesa** com mouse/atalho: corte, dissolve, T-bar, FTB, tally.
- Aba encoberta reduz `requestAnimationFrame`: chame `Page.bringToFront` antes de medir animação.
- **Mudança em chamada/vídeo exige teste manual do dono** (G7) antes de subir.

## Armadilhas comuns

| Sintoma | Causa provável | Correção |
|---|---|---|
| Convidado não conecta na mesma rede | hairpin NAT no roteador | usar link LAN; TURN/relay |
| Link externo "não existe" | cache negativo de DNS | testar na borda, não no DNS |
| Host trava com 2+ convidados | retorno em resolução alta | voltar a 960×540@30; medir CPU |
| Vídeo congela ao ajustar bitrate | troca de escala reinicia encoder | reaplicar com atraso; evitar mudanças frequentes |
| Áudio some ao esconder vídeo | acoplamento de track | mixar áudio separado |
| Túnel cai | Cloudflare encerrou processo | fallback localhost.run; verificar `killReason` |

## Não faz parte (ainda)

SFU/multihost, ingest RTMP, 4K/HDR/DRM, composição na nuvem. Mantenha o caso "host + convidados".
