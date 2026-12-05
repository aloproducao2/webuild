---
name: webuild-hub
description: Use ao compartilhar um projeto webuild para colaboração ao vivo: criar sala, gerar link público temporário por túnel Cloudflare, convidar pessoas, acompanhar mensagens e status do gate. Também cobre o que visitantes podem e não podem acessar e como encerrar o link.
license: AGPL-3.0-only
version: 0.2.0
---

# webuild hub — colaboração ao vivo com link temporário

O anfitrião constrói no próprio computador. Quem recebe o link acompanha a sala, opina e vê o gate —
sem acessar o projeto, as chaves ou as configurações.

## Criar o link (interface)

1. Abra o projeto no webuild.
2. Clique **Compartilhar**.
3. Clique **Criar link público**.
4. Copie o link e envie a quem vai colaborar.
5. Para encerrar, clique **Encerrar link** (o túnel cai e o endereço deixa de existir).

Requisito: [`cloudflared`](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/)
no PATH ou em `~/.webuild/bin/`. O túnel é criado sob demanda e encerrado ao parar.

## API

```http
POST /api/share/start   { "path": "<pasta do projeto>", "title": "opcional" }
GET  /api/share
POST /api/share/stop
```

Resposta do start: `{ room_id, tunnel_url, room_url, room }`.

## O que o visitante vê

- `/room/<id>` — sala: projeto, resumo, IDs de spec, mensagens e status do gate.
- `/hub` — lista das salas abertas.
- `/api/room/<id>` — snapshot da sala.
- `POST /api/room/<id>/messages` — enviar mensagem (autor obrigatório).

**Bloqueado para visitantes (403):** `/api/settings`, `/api/projects`, `/api/project`, `/api/file`,
`/api/gate`, `/api/agent`, `/api/chat`, `/api/prompt`, rotas de anfitrião e arquivos do projeto.
A detecção de acesso externo usa IP, `Host` e cabeçalhos de proxy (`CF-Connecting-IP`, `X-Forwarded-For`).

## Fluxo de colaboração

1. Convidado manda uma ideia ou reporta um problema na sala.
2. O anfitrião lê (a interface mostra as mensagens de convidados no chat).
3. O anfitrião pede ao motor: a mensagem da sala entra como contexto do prompt.
4. O motor escreve teste + implementação; o gate roda; o resultado é postado na sala como mensagem do
   sistema (`Gate passou` / `Gate NÃO passou`).
5. O que sobe é só o que passou — a conversa não decide, o teste decide.

## Cuidados

- **Temporário por design:** o link morre quando você encerra. Não trate como hospedagem permanente.
- **Sem segredos na sala:** mensagens de convidados são visíveis para todos com o link.
- **Um link por vez:** o servidor mantém um túnel ativo; criar de novo reaproveita o mesmo túnel.
- Se o link não abrir, verifique DNS/proxy da rede; o túnel pode demorar alguns segundos após aparecer.
- O hub é para acompanhar e opinar. Edição remota direta é o próximo passo (propostas com gate).
