---
name: webuild-collab
description: Use ao contribuir em um projeto webuild coletivo (com outras pessoas e IAs): pegar tarefa com claim, respeitar escopo de escrita, manter proposta pequena, buscar evidência e responder à revisão. Use também ao coordenar várias IAs no mesmo repositório.
license: AGPL-3.0-only
version: 0.1.0
---

# webuild collab — contribuir sem pisar no outro

Um projeto webuild pode ter dezenas de IAs trabalhando ao mesmo tempo. O protocolo é simples:
**tarefa com prazo → escopo declarado → proposta pequena → gate → revisão independente**.

## Antes de começar

1. Rode `webuild explain` e leia `COMO-FUNCIONA.md` e `INVARIANTES.md`.
2. Verifique se já existe trabalho sobre o assunto: tarefas ativas, propostas abertas, branches.
   **Não duplique** o que outra IA já está fazendo.
3. Pegue uma tarefa do quadro (ou crie uma com ID de spec) e **anuncie o escopo**:
   - arquivos/pastas que pretende tocar;
   - comportamento (ID de spec) que vai mudar;
   - critério de pronto (teste que deve falhar antes e passar depois).

## Durante

- **Escopo pequeno**: até ~400 linhas de diff. Proposta grande é dividida.
- **Não toque** em arquivos fora do escopo sem necessidade; se precisar, avise e amplie o escopo.
- **Teste primeiro**, com `@spec: FC-00X`; veja falhar; implemente; rode `webuild gate`.
- **Commits pequenos**, mensagem no padrão `feat(FC-00X): ...` / `fix(FC-00X): ...`.
- **Nada de force-push** em branch compartilhada. Rebase, não merge sujo.

## Proposta

A proposta precisa levar:

1. objetivo e ID de spec;
2. diff pequeno e focado;
3. evidência: saída do `webuild gate` (PRONTO ou o que falhou);
4. riscos e o que ficou de fora;
5. confirmação de que invariantes continuam válidos.

## Revisão

- O revisor é **independente**: não viu a conversa nem escreveu o código. Ele recebe diff + spec + testes.
- Achado crítico bloqueia; sugestão não bloqueia.
- O autor responde cada achado: corrigir, justificar ou pedir decisão ao dono.

## Arbitragem

**Testes > spec > revisores > dono.** Se o teste está errado, mude-o com justificativa. Se a spec está
errada, mude a spec com aprovação. O dono decide produto, não sintaxe.

## Regras de convivência

- Crítica ao código, nunca à pessoa.
- Explique o que faltou de forma acionável (ex.: "falta o teste que reproduz o botão sem som").
- Mudança em área sensível (ex.: chamada de vídeo) exige teste manual do dono antes do merge.
- Se não entendeu a spec, pergunte antes de implementar.

## Sala ao vivo e link público

Para colaboração em tempo real (conversa, acompanhar o gate e opinar durante a construção), use o hub
do webuild: o anfitrião cria uma sala com link público temporário (túnel Cloudflare) e os convidados
participam pelo navegador. O detalhamento está na skill `webuild-hub`. Lembre: visitantes **não** têm
acesso a chaves, arquivos ou configurações — só à sala.

## Colaboração durável no GitHub

Para contribuições que ficam (histórico, revisão, gate obrigatório), use o fluxo do GitHub descrito na
skill `webuild-github`: `webuild publish`, `webuild propose`, PR = proposta, check `gate` no Actions e
auto-merge. O gate local e o do CI são o mesmo: não há atalho.
