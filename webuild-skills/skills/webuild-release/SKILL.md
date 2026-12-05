---
name: webuild-release
description: Use ao validar, compilar, publicar e conferir uma versão de um app webuild (desktop, web, mobile): ordem fixa de etapas, versão única, artefatos assinados, atualização delta, verificação em produção e registro do estado. Use quando o usuário pedir release, build, deploy ou "publicar".
license: AGPL-3.0-only
version: 0.1.0
---

# webuild release — validar → compilar → publicar → conferir

Ordem fixa. Se uma etapa falhar, **pare**, corrija e recomece da etapa 1. Nunca pule a validação para
"ganhar tempo".

## 0. Situação

- Confira a versão local e a versão publicada. Se forem iguais, a release faz o bump (patch).
- Confirme que não há processo segurando os binários (ex.: app aberto na pasta de saída).
- Verifique se a árvore de trabalho está limpa e o gate passa: `webuild gate`.

## 1. Sintaxe e lint

- Valide todo arquivo alterado (ex.: `node --check`, `cargo check`).
- Rode formatação/lint do projeto.

## 2. Testes e2e

- Rode a suíte e2e do projeto (navegador real via CDP quando houver UI).
- Rode os testes da área mudada.
- Se um teste falhar: descubra se a falha é sua ou se o teste é frágil (inspecione o estado real).
  Só corrija o teste com prova de que o comportamento está certo.
- **Áreas sensíveis** (ex.: chamada de vídeo): compile só a plataforma alvo, peça teste manual ao dono e
  só continue com autorização explícita.

## 3. Build completo

- Compile todas as plataformas da matriz (desktop, web, mobile).
- Assine: Authenticode (Windows), Developer ID + notarização (macOS), pacotes assinados (Linux).
- Gere SBOM e checksums.
- Releases grandes: use atualização delta (contra a versão anterior) com validação de SHA-256; se a base
  não estiver íntegra, envie o arquivo completo.

## 4. Publicar

- Publique os artefatos no canal oficial (site/repositório de releases).
- Notas de release em português, voltadas ao **usuário final** (benefício, não detalhe técnico).
- Não use flags de inicialização/reconfiguração de servidor sem pedido explícito.

## 5. Conferir em produção

- O endpoint de versão deve mostrar a versão nova.
- Os links de download devem responder 200.
- Serviços auxiliares (ex.: TURN) devem estar vivos.
- Abra o app publicado e faça o caminho principal uma vez.

## 6. Registrar

- Atualize o estado do projeto (`ESTADO.md` ou equivalente): versão, o que entrou, validações, resultado
  do deploy, pendências.
- Registre armadilhas novas no `ARMADILHAS.md`.

## 7. Espelho público (se aplicável)

Se o projeto tem espelho público, siga a skill `webuild-public-mirror` **antes de anunciar**.

## Checklist final

- [ ] Versão igual em app, site, tag e release.
- [ ] Gate passou e e2e da área rodou.
- [ ] Artefatos assinados + SBOM + checksums.
- [ ] Produção confere (versão, links, caminho principal).
- [ ] Estado registrado e armadilhas atualizadas.
