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

// Principal (com preferências de exemplo)
if (shots.includes('main')) {
  await send('Page.navigate', { url: appUrl + '/' });
  await sleep(900);
  await evaluate("localStorage.setItem('webuild.userName','Miguel');localStorage.setItem('webuild.fun','1');localStorage.setItem('webuild.specialist','maestro');location.reload();");
  await sleep(2600);
  // Fecha o assistente que abre sozinho quando não há IA configurada.
  await evaluate("document.querySelectorAll('.modal:not(.hidden) [data-close]').forEach((button) => button.click());");
  await sleep(400);
  await shot('ui.png');
}

// Assistente de configuração de IA
if (shots.includes('setup')) {
  await evaluate("document.querySelector('#btnSetup')?.click()");
  await sleep(1600);
  await shot('ui-setup.png');
  await evaluate("document.querySelector('[data-close=modalSetup]')?.click()");
  await sleep(300);
}

// Chat com delegação do Maestro
if (shots.includes('chat')) {
  await evaluate("(() => { const input = document.querySelector('#input'); input.value = 'Precisamos de um teste para nome composto.'; document.querySelector('#btnSend').click(); })()");
  await sleep(7000);
  await shot('ui-chat.png');
}

// Motores
if (shots.includes('engines')) {
  await evaluate("document.querySelector('#btnSettings')?.click()");
  await sleep(900);
  await shot('ui-engines.png');
  await evaluate("document.querySelector('[data-close=modalSettings]')?.click()");
  await sleep(400);
}

// Consentimento de analytics (perfil novo)
if (shots.includes('consent')) {
  await evaluate("document.querySelectorAll('.modal:not(.hidden) [data-close]').forEach((button) => button.click());");
  await sleep(400);
  const consentBefore = await evaluate("window.webuildAnalytics ? window.webuildAnalytics.hasConsent() : 'missing'");
  const bannerVisible = await evaluate("!!document.querySelector('#consentBanner') && !document.querySelector('#consentBanner').classList.contains('hidden')");
  const gaBefore = await evaluate("Array.from(document.scripts).some((s) => s.src.includes('googletagmanager'))");
  console.log('consent before:', consentBefore, '| banner:', bannerVisible, '| ga loaded:', gaBefore);
  await shot('ui-consent.png');
  await evaluate("document.querySelector('#btnConsentAccept')?.click()");
  await sleep(1500);
  const consentAfter = await evaluate("window.webuildAnalytics?.hasConsent()");
  const gaAfter = await evaluate("Array.from(document.scripts).some((s) => s.src.includes('googletagmanager'))");
  console.log('consent after accept:', consentAfter, '| ga loaded:', gaAfter);
}

// Equipe
if (shots.includes('team')) {
  await evaluate("document.querySelector('#teamBar #btnTeamMore')?.click();");
  await sleep(500);
  await evaluate("document.querySelector('#btnTeam')?.click()");
  await sleep(700);
  await shot('ui-team.png');
  await evaluate("document.querySelector('[data-close=modalTeam]')?.click()");
  await sleep(300);
}

// Gate localizado
if (shots.includes('gate')) {
  await evaluate("document.querySelectorAll('.modal:not(.hidden) [data-close]').forEach((button) => button.click());");
  await sleep(300);
  await evaluate("document.querySelector('#btnGate')?.click()");
  await sleep(7000);
  await shot('ui-gate.png');
}

// GitHub
if (shots.includes('github')) {
  await evaluate("document.querySelectorAll('.modal:not(.hidden) [data-close]').forEach((button) => button.click());");
  await sleep(400);
  await evaluate("document.querySelector('#btnGithub')?.click()");
  await sleep(7000);
  const githubStatusText = await evaluate("document.querySelector('#githubStatus')?.textContent || 'sem elemento'");
  console.log('github status:', String(githubStatusText).slice(0, 160));
  const probe = await evaluate("fetch('/api/github').then(r => r.text()).then(t => t.slice(0,160)).catch(e => 'FETCH_ERR ' + e)");
  console.log('fetch probe:', String(probe).slice(0, 200));
  await sleep(2000);
  await shot('ui-github.png');
  await evaluate("document.querySelector('[data-close=modalGithub]')?.click()");
  await sleep(300);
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
