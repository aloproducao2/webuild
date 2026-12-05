---
name: webuild-public-mirror
description: Use ao espelhar código de um projeto webuild em repositório público de forma limpa e segura: allowlist, nunca "git add .", sanitização de segredos, ZIP de fonte a partir de commit limpo e verificação anônima antes de divulgar.
license: AGPL-3.0-only
version: 0.1.0
---

# webuild public mirror — público sem vazar

> **Regra de ouro:** o repositório público não é um `git add .` da pasta do projeto.
> É um **export por allowlist**, com a mesma versão da release, histórico limpo e nada que o público
> não precisa.

## Invariantes

- **Uma versão só:** código = tag = release.
- **Nunca** copie a árvore inteira da pasta de desenvolvimento.
- **Nunca** use `git add .` a partir da pasta de desenvolvimento.
- **Nunca** force-push nem recrie o repositório para "resolver".
- README, screenshots e avisos de licença do espelho são mantidos, não sobrescritos às cegas.

## O que fica fora (sempre)

```text
landpage/ ou site/ (marketing)      deploy/ e scripts de deploy
docs internos (docs/ai, docs/designs, planos, press kit)
dados de usuário                    gravações/backups
dist/, build/tmp/, node_modules/    bancos e logs
.env e variantes                    keystores, certificados, chaves SSH
segredos de TURN/API               credenciais de VPS
```

## Procedimento

1. **Sincronizar por allowlist** (robocopy/rsync com exclusões; código, licenças, testes, docs públicos,
   workflows de build).
2. **Ajustar arquivos públicos**: `package.json`/manifestos sem scripts internos; README de vitrine;
   versão atualizada.
3. **Sanitizar** antes do commit:
   - normalizar fim de linha (LF);
   - `git status --short` e conferir nomes proibidos;
   - varredura de segredos (gitleaks ou equivalente);
   - procurar IPs, `root@`, chaves privadas em arquivos rastreados.
4. **Commit, tag e release:**
   - `git diff --cached --check`;
   - commit `Release vX.Y.Z`;
   - push sem force;
   - tag anotada;
   - ZIP de fonte gerado com `git archive` do commit limpo (nunca o ZIP privado de empacotamento).
5. **Verificação anônima** (obrigatória): abra o repositório sem estar logado; se der 404, pare e avise
   (é restrição de conta, não do README). Confirme main, tag, release, README e ausência de docs internos.
6. **Registrar** no estado do projeto: versão, commit, tag, SHA do ZIP e resultado da verificação.

## Se algo der errado

| Problema | Ação |
|---|---|
| Arquivo interno apareceu no `git status` | remova antes do commit; nunca "corrija depois" |
| Segredo já foi enviado | não esconda com novo commit; avise, rotacione e combine a limpeza |
| 404 anônimo | pare; é restrição de conta |
| Tag/release já existe | confira se aponta para o commit certo; não mova tag publicada sem autorização |
| ZIP com docs internos | descarte e gere de novo do commit limpo |
