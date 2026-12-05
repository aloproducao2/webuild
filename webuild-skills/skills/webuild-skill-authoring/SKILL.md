---
name: webuild-skill-authoring
description: Use quando for criar, revisar ou organizar skills para IAs de forma barata e testável (formato SKILL.md do webuild/Agent Skills): destilar de uma sessão, limitar tamanho, declarar capabilities, escrever testes da skill e publicar no registry git.
license: AGPL-3.0-only
version: 0.1.0
---

# webuild skill authoring — conhecimento que cabe no contexto

Uma skill é uma pasta com instruções curtas, scripts opcionais e **testes próprios**. O objetivo é que
a próxima IA não precise redescobrir o que a anterior aprendeu.

## Anatomia

```text
skills/normalizar-audio/
├── SKILL.md            # frontmatter + instruções
├── scripts/
│   └── normalize.sh    # opcional
└── tests/
    ├── fixture.wav
    └── expected.json
```

```markdown
---
name: normalizar-audio
description: Use quando o usuário pedir exportar, normalizar ou publicar áudio (WAV/MP3/FLAC) com loudness -14 LUFS.
version: 0.1.0
license: AGPL-3.0-only
capabilities: [fs:read, fs:write, exec:ffmpeg]
---

# Quando usar
...

# Como fazer
...

# Critérios de sucesso
...
```

## Regras de ouro

- **Tamanho:** ≤ 2.000 tokens (ideal 500–1.500). Skill grande vira skill de conhecimento + skill de
  ferramenta.
- **Uma skill = um procedimento.** Histórico fica em outro lugar.
- **Descrição com gatilhos:** a primeira frase precisa dizer *quando* usar, com palavras que o usuário
  usaria ("exportar", "publicar", "cortar vídeo").
- **Capabilities declaradas** para scripts: `fs:read`, `fs:write`, `net:*`, `exec:*`. Sem declaração, o
  sandbox nega.
- **Teste próprio:** fixtures + asserts. Skill sem teste não publica.
- **Sem segredos, IPs, caminhos internos ou dados pessoais.**

## Criação barata (fluxo)

1. **Capturar:** depois de resolver uma tarefa repetível, peça à IA para destilar o passo a passo.
   Comando alvo: `webuild skill from-session` (quando disponível; até lá, escrita guiada).
2. **Destilar:** problema → gatilhos → passos → armadilhas → critérios de sucesso.
3. **Reduzir:** corte tudo que a IA já sabe; mantenha o que é específico deste projeto/domínio.
4. **Testar:** `webuild skill test skills/nome` (ou executar as fixtures manualmente).
5. **Lint:** frontmatter válido, descrição com gatilho, capabilities coerentes, links vivos.
6. **Publicar:** `webuild skill publish` (quando disponível) abre proposta para o registry — que é um
   repositório git, não um servidor especial.

## Organização

- **Namespaces:** `@broadcast/webrtc`, `@audio/normalizar`, `@ui/acessibilidade`.
- **Semver + lock:** o projeto guarda `skills.lock` com versões exatas.
- **Divulgação progressiva:** o agente vê catálogo curto (nome + descrição); carrega o texto completo só
  quando usa.
- **Pacotes por vertical:** todo kit nasce com 5 skills — contexto, mecanismo, operação, distribuição e
  conteúdo (o padrão do CastDeck).
- **Deprecação:** mantenha a versão antiga instalável, avise a substituta.

## Custo

- Destilar uma skill: ~1–4k tokens.
- Testar: local, custo zero.
- Ganho: as próximas dezenas de tarefas iguais não pagam a re-derivação.

## Anti-padrões

- Skill que repete o README do projeto.
- Skill gigante com tudo dentro.
- Skill sem teste que "só funciona na minha máquina".
- Skill que pede segredo, senha ou chave.
