---
name: webuild-team
description: Use para trabalhar com a equipe de subagentes do webuild (Maestro, Construtor, Testador, Crítico, Arquiteto, Designer, Streamer, Narrador, Guardião): escolher o especialista certo, delegar tarefas, personalizar apelido e tom divertido. Use também ao configurar prompts de personalidade por área.
license: AGPL-3.0-only
version: 0.3.0
---

# webuild team — especialistas por área

O webuild tem uma equipe de subagentes pronta. Cada um tem uma área e uma personalidade própria; o
**Maestro** coordena e pode **delegar** para quem entende do assunto.

## A equipe

| Emoji | Especialista | Área | Chamada |
|---|---|---|---|
| 🎛️ | **Maestro** | coordenação | "Bora montar o time?" |
| 🔧 | **Construtor** | implementação | "Menos código, mais funcionando." |
| 🧪 | **Testador** | testes e TDD | "Se não falha antes, não vale." |
| 🧐 | **Crítico** | revisão | "Eu não vi a conversa. Prove." |
| 📐 | **Arquiteto** | arquitetura e spec | "A menor estrutura que resolve." |
| 🎨 | **Designer** | interface e experiência | "Se a pessoa precisa de manual, o design falhou." |
| 📡 | **Streamer** | áudio, vídeo e live | "Latência baixa, convidado feliz." |
| 📖 | **Narrador** | documentação e skills | "Se ninguém entende, não está pronto." |
| 🛡️ | **Guardião** | segurança e licenças | "Chave no código? Nem pensar." |

## Como funciona a delegação

1. Você (ou o usuário) escolhe um especialista na barra da equipe.
2. Se for o **Maestro**, ele pode chamar `ask_specialist` com `{ specialist, task }`.
3. O webuild roda o especialista escolhido com o mesmo motor, em um contexto próprio, com as mesmas
   ferramentas (ler, escrever, rodar gate).
4. A atividade aparece no chat como linhas do subagente: assumiu → passos → conclusão.
5. O resultado volta para o Maestro, que valida e continua.

Limites: **um nível de delegação** (especialista não delega), no máximo **3 delegações** por tarefa, e
cada especialista tem no máximo **8 passos**.

## Quando usar cada um

- Pedido vago/amplo → **Maestro** (ele decide e delega).
- "Implemente X" → **Construtor**.
- "Prove que funciona" / bug → **Testador**.
- "Revise sem viés" → **Crítico**.
- "Como organizar" / spec → **Arquiteto**.
- "Tela, texto, acessibilidade" → **Designer**.
- "WebRTC, live, áudio, vídeo" → **Streamer**.
- "Documenta isso" / "como funciona?" → **Narrador**.
- "Isso é seguro?" / licença / dependências → **Guardião**.

## Personalização

Na interface, **👥 Equipe**:

- escolha o especialista ativo (a barra de avatares também troca);
- diga **como te chamar** (o especialista usa seu nome);
- ligue/desligue o **tom divertido** (humor leve e emojis) ou sério.

O tom divertido não relaxa o TDD: as regras de spec, teste e gate continuam iguais.

## API

```http
GET /api/team
# → { specialists: [{ id, name, emoji, color, area, tagline, can_delegate }], default: "maestro" }
```

Para executar com um especialista:

```http
POST /api/chat     { "path": "...", "message": "...", "specialist": "testador", "fun": true, "user_name": "Ana" }
POST /api/agent    { "path": "...", "message": "...", "specialist": "maestro", "fun": true, "user_name": "Ana" }
POST /api/prompt   { "path": "...", "message": "...", "specialist": "designer" }
```

## Editar personalidades

Os prompts ficam em `crates/webuild-cli/src/team.rs` (uma entrada por especialista: `name`, `emoji`,
`color`, `area`, `tagline`, `prompt`, `can_delegate`). Mantenha:

- prompt curto e específico da área;
- regras do webuild (spec, teste, gate) sempre citadas;
- tom divertido sem prejudicar precisão.

## Regras

- O especialista **não** decide que está pronto: quem decide é o gate.
- Delegação não remove responsabilidade: o Maestro ainda confere o resultado.
- Não invente especialistas novos por mensagem; use os configurados.
- Em área sensível (chamada de vídeo, segurança), o teste manual continua obrigatório.
