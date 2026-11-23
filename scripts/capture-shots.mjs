// Captura telas da interface (principal, motores, compartilhar e sala) via CDP.
// Uso: node scripts/capture-shots.mjs <room_id>
// Requer Edge/Chromium com --remote-debugging-port=9333 e o servidor do webuild rodando.

import { writeFileSync } from 'node:fs';

const cdp = process.env.CDP || 'http://127.0.0.1:9333';
const appUrl = process.env.APP || 'http://127.0.0.1:4317';
const roomId = process.argv[2] || process.env.ROOM_ID || '';
const outDir = process.env.OUT_DIR || 'D:/WE-BUILD/docs';

async function findPage() {
  for (let i = 0; i < 60; i += 1) {
    try {
      const tabs = await (await fetch(`${cdp}/json`)).json();
      const page = tabs.find((tab) => tab.type === 'page' && tab.url.startsWith('http'));
      if (page) return page;
    } catch { /* subindo */ }
    await new Promise((resolve) => setTimeout(resolve, 300));
  }
  throw new Error('nenhuma aba no CDP');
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
  const id = nextId++;
  ws.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve) => pending.set(id, resolve));
}
async function evaluate(expression) {
  const response = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  return response.result?.result?.value;
}
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function shot(name) {
  const result = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(`${outDir}/${name}`, Buffer.from(result.result.data, 'base64'));
  console.log('salvo', `${outDir}/${name}`);
}

await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });

const shots = (process.env.SHOTS || 'main,engines,share,room').split(',').map((s) => s.trim());

// Principal
if (shots.includes('main')) {
  await send('Page.navigate', { url: appUrl + '/' });
  await sleep(2200);
  await shot('ui.png');
}

// Motores
if (shots.includes('engines')) {
  await evaluate("document.querySelector('#btnSettings')?.click()");
  await sleep(900);
  await shot('ui-engines.png');
  await evaluate("document.querySelector('[data-close=modalSettings]')?.click()");
  await sleep(400);
}

// Compartilhar
if (shots.includes('share')) {
  await evaluate("document.querySelector('#btnShare')?.click()");
  await sleep(1800);
  await shot('ui-share.png');
  await evaluate("document.querySelector('[data-close=modalShare]')?.click()");
  await sleep(300);
}

// Sala colaborativa
if (shots.includes('room') && roomId) {
  await send('Page.navigate', { url: `${appUrl}/room/${roomId}` });
  await sleep(2200);
  await shot('ui-room.png');
}

ws.close();
process.exit(0);
