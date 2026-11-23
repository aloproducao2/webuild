// Provedor OpenAI-compatível simulado, para testar o motor de construção do webuild
// sem gastar chave de API. Ele executa um roteiro: escreve teste, implementação, spec,
// roda o gate e termina.
//
// Uso: node scripts/mock-provider.mjs 4331
// Requer: variável MOCK_PROJECT apontando para um projeto webuild (criado com webuild new).

import http from 'node:http';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const port = Number(process.argv[2] || 4331);
const project = process.env.MOCK_PROJECT || process.cwd();

function crateName() {
  try {
    const cargo = readFileSync(join(project, 'Cargo.toml'), 'utf8');
    const match = cargo.match(/^\s*name\s*=\s*"([^"]+)"/m);
    return match ? match[1] : 'demo_app';
  } catch {
    return 'demo_app';
  }
}

function currentLib() {
  try {
    return readFileSync(join(project, 'src/lib.rs'), 'utf8');
  } catch {
    return '';
  }
}

function toolCall(id, name, args) {
  return {
    id,
    type: 'function',
    function: { name, arguments: JSON.stringify(args) },
  };
}

function response(message) {
  return JSON.stringify({ choices: [{ message }] });
}

let step = 0;
let delegateStep = 0;

const server = http.createServer((req, res) => {
  let body = '';
  req.on('data', (chunk) => { body += chunk; });
  req.on('end', () => {
    if (!req.url.includes('/chat/completions')) {
      res.writeHead(404);
      res.end('not found');
      return;
    }
    if (process.env.MOCK_DELEGATE === '1') {
      let message;
      if (delegateStep === 0) {
        message = {
          role: 'assistant',
          content: 'Vou chamar o Testador.',
          tool_calls: [toolCall('s1', 'ask_specialist', {
            specialist: 'testador',
            task: 'Crie um teste FC-902 para saudar com nome composto.',
          })],
        };
      } else if (delegateStep === 1) {
        message = { role: 'assistant', content: 'Teste FC-902 escrito e falhando.' };
      } else {
        message = { role: 'assistant', content: 'Delegação concluída: o Testador cuidou do teste.' };
      }
      delegateStep += 1;
      console.log(`[mock] delegação, request ${delegateStep}`);
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end(response(message));
      return;
    }
    const crate = crateName();
    const testContent = `// @spec: FC-002
use ${crate}::somar;

#[test]
fn soma_simples() {
    assert_eq!(somar(2, 3), 5);
}

#[test]
fn soma_com_negativos() {
    assert_eq!(somar(-2, 3), 1);
}
`;
    const libContent = `${currentLib().trimEnd()}

/// Soma dois números.
///
/// @spec: FC-002
pub fn somar(a: i32, b: i32) -> i32 {
    a + b
}
`;
    const specContent = `# FC-002 — Soma

**ID:** FC-002
**Status:** ativo

## Comportamento
- \`somar(a, b)\` devolve a soma dos dois números.

## Critérios de aceite
- [ ] \`tests/fc_002.rs\` passa.
`;

    let message;
    if (step === 0) {
      message = {
        role: 'assistant',
        content: 'Vou escrever o teste primeiro (FC-002).',
        tool_calls: [toolCall('c1', 'write_file', { path: 'tests/fc_002.rs', content: testContent })],
      };
    } else if (step === 1) {
      message = {
        role: 'assistant',
        content: 'Agora a implementação mínima.',
        tool_calls: [toolCall('c2', 'write_file', { path: 'src/lib.rs', content: libContent })],
      };
    } else if (step === 2) {
      message = {
        role: 'assistant',
        content: 'Atualizando a spec.',
        tool_calls: [toolCall('c3', 'write_file', { path: 'spec/comportamento/FC-002-soma.md', content: specContent })],
      };
    } else if (step === 3) {
      message = {
        role: 'assistant',
        content: 'Rodando o gate.',
        tool_calls: [toolCall('c4', 'run_gate', {})],
      };
    } else {
      message = {
        role: 'assistant',
        content: 'Pronto: implementei somar com teste FC-002 e o gate passou.',
      };
    }
    step += 1;
    console.log(`[mock] request ${step} — ${req.url}`);
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(response(message));
  });
});

server.listen(port, '127.0.0.1', () => {
  console.log(`[mock] provedor OpenAI fake em http://127.0.0.1:${port} (projeto: ${project})`);
});
