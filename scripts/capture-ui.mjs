// Captura docs/ui.png com o gate já rodado, via CDP do Edge/Chromium.
// Uso: node scripts/capture-ui.mjs [saida.png]
// Requer: Edge/Chrome com --remote-debugging-port=9333 aberto na interface.

import { writeFileSync } from 'node:fs';

const cdp = process.env.CDP || 'http://127.0.0.1:9333';
const appUrl = process.env.APP || 'http://127.0.0.1:4317/';
const out = process.argv[2] || 'D:/WE-BUILD/docs/ui.png';

async function findPage() {
  for (let i = 0; i < 60; i += 1) {
    try {
      const tabs = await (await fetch(`${cdp}/json`)).json();
      const page = tabs.find((tab) => tab.type === 'page' && tab.url.startsWith('http'));
      if (page) return page;
    } catch {
      /* ainda subindo */
    }
    await new Promise((resolve) => setTimeout(resolve, 300));
  }
  throw new Error('nenhuma aba no CDP; o Edge está rodando com --remote-debugging-port=9333?');
}

const page = await findPage();
const ws = new WebSocket(page.webSocketDebuggerUrl);
const pending = new Map();
let nextId = 1;

ws.addEventListener('message', (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) {
    pending.get(message.id)(message);
    pending.delete(message.id);
  }
});

await new Promise((resolve, reject) => {
  ws.addEventListener('open', resolve, { once: true });
  ws.addEventListener('error', reject, { once: true });
});

function send(method, params = {}) {
  const id = nextId;
  nextId += 1;
  ws.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve) => pending.set(id, resolve));
}

async function evaluate(expression) {
  const response = await send('Runtime.evaluate', {
    expression,
    returnByValue: true,
    awaitPromise: true,
  });
  return response.result?.result?.value;
}

await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', {
  width: 1440,
  height: 900,
  deviceScaleFactor: 1,
  mobile: false,
});

// Garante que a página abriu o app certo e espera o projeto carregar.
await send('Page.navigate', { url: appUrl });
await new Promise((resolve) => setTimeout(resolve, 1600));

const hasProject = await evaluate("!!document.querySelector('.project-item')");
if (!hasProject) {
  throw new Error('a interface não carregou nenhum projeto (a raiz do servidor tem projetos?)');
}

await evaluate("document.querySelector('#btnGate')?.click()");
for (let i = 0; i < 60; i += 1) {
  const banner = await evaluate("document.querySelector('.gate-banner')?.className || ''");
  if (banner.includes('ok') || banner.includes('fail')) break;
  await new Promise((resolve) => setTimeout(resolve, 500));
}
await new Promise((resolve) => setTimeout(resolve, 900));

const shot = await send('Page.captureScreenshot', { format: 'png' });
writeFileSync(out, Buffer.from(shot.result.data, 'base64'));
console.log(`screenshot salvo em ${out}`);
ws.close();
process.exit(0);
