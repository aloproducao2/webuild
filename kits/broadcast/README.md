# BroadcastKit — estúdio de live local-first

Estrutura pronta para criar apps de transmissão ao vivo com convidados, no estilo "OBS + StreamYard,
mas local": o apresentador transmite do próprio computador, a mídia não passa por servidor, e cada
convidado entra pelo navegador.

Este kit nasce da arquitetura do **CastDeck**, que já roda em produção. Ele não é um app — é o esqueleto
de arquitetura, spec, invariantes, armadilhas e testes que um projeto webuild de broadcast deve seguir.

## Como usar

1. Crie o projeto:

   ```sh
   webuild new meu-estudio --name "Meu Estúdio" --summary "Live com convidados, local e sem mensalidade."
   ```

2. Copie para o projeto os documentos e specs deste kit:

   ```powershell
   Copy-Item .\kits\broadcast\COMO-FUNCIONA.md .\meu-estudio\
   Copy-Item .\kits\broadcast\INVARIANTES.md .\meu-estudio\
   Copy-Item .\kits\broadcast\ARMADILHAS.md  .\meu-estudio\
   Copy-Item -Recurse .\kits\broadcast\spec\* .\meu-estudio\spec\
   ```

3. Ajuste `webuild.toml`: `[kit] name = "broadcast"`, matriz com `android`, e `manual = ["broadcast/chamada"]`
   para exigir teste manual do dono em mudanças de chamada.
4. Implemente os módulos na ordem dos IDs de spec (`FC-001` chamada, `FC-002` mesa, `FC-003` transmissão)
   e mantenha os e2e da seção de testes do `COMO-FUNCIONA.md`.

## O que já vem pronto (e o que falta)

Pronto como **conhecimento e contrato**: topologia, módulos, invariantes, rede, mesa de corte, testes
e2e, armadilhas documentadas.

Falta como **código**: a implementação em si. A referência viva é o CastDeck
([github.com/aloproducao2/castdeck-local](https://github.com/aloproducao2/castdeck-local), AGPL-3.0-only
com opção comercial). Um projeto derivado do CastDeck mantém essa licença; um projeto independente pode
usar MIT desde que não copie código AGPL.

## Licença

- Documentação deste kit: AGPL-3.0-only (mesma licença do webuild).
- Código derivado do CastDeck: AGPL-3.0-only + opção comercial (respeite a licença de origem).
