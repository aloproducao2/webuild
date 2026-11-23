# Armadilhas — BroadcastKit

Formato: sintoma → causa provável → correção.

## Rede

- **Convidado não conecta na mesma rede.** Causa: hairpin NAT no roteador. Correção: oferecer o link da
  rede local explicitamente; TURN/relay como fallback.
- **Link externo "não existe" logo depois de aparecer.** Causa: cache negativo de DNS. Correção: testar
  direto na borda (IP da borda + SNI/Host), nunca pelo DNS do sistema.
- **Túnel cai.** Causa: processo do túnel encerrado. Correção: fallback para o segundo provedor; mostrar
  o motivo no painel.

## Chamada e qualidade

- **Host trava com 2+ convidados.** Causa: retorno em resolução alta (1 canvas + 1 encoder por convidado).
  Correção: 960×540@30; medir CPU; limitar convidados por hardware.
- **Vídeo congela ao ajustar bitrate.** Causa: troca de `scaleResolutionDownBy` reinicia o encoder.
  Correção: reaplicar parâmetros com atraso e evitar mudanças frequentes; medir com convidado real.
- **`sender.setParameters` não faz efeito.** Causa: chamado antes da negociação. Correção: reaplicar
  depois de negociar.
- **Teste local não mostra o problema.** Causa: mesma máquina esconde rede. Correção: usar estatísticas
  (`getStats`) e um convidado em outra rede.

## Áudio

- **Áudio some ao esconder o vídeo.** Causa: áudio acoplado à visibilidade. Correção: mixar áudio separado
  do vídeo; track do programa própria.
- **Eco no convidado.** Causa: mix-minus ausente. Correção: mandar ao convidado o programa sem a voz dele.

## Mesa

- **Dissolve trava/atravessa.** Causa: trocar `take` antes da transição. Correção: `transition` antes;
  `resumeMix` se soltar no meio.
- **Tally errado.** Causa: envio a cada frame. Correção: só enviar quando `{pgm, pvw}` mudar.

## Build e release

- **Windows não compila porque o app está aberto.** Causa: arquivo de saída em uso (`EBUSY`).
  Correção: fechar o app antes do build; retomar com a mesma versão.
- **Delta de atualização falha.** Causa: versão anterior ausente ou SHA-256 diferente. Correção: manter a
  versão anterior; se não bater, enviar o arquivo completo.
