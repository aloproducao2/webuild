# Invariantes — Demo App

Regras que nunca podem quebrar. Cada uma deve ter pelo menos um teste.

1. `saudar` nunca entra em pânico e nunca devolve string vazia.
   - Teste: `tests/fc_001.rs`.
2. Toda mudança de comportamento tem um teste novo citando `@spec: FC-00X`.
3. O projeto compila e roda os testes em todas as plataformas da matriz.
