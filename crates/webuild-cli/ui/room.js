'use strict';

/* Sala colaborativa pública do webuild. */

const roomId = location.pathname.replace(/^\/room\//, '').split('/')[0];
const state = { snapshot: null, timer: null };

const $ = (sel) => document.querySelector(sel);

function esc(text) {
  return String(text ?? '').replace(/[&<>"']/g, (c) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  }[c]));
}

function toast(message, isError = false) {
  const el = $('#roomBanner');
  el.textContent = message;
  el.className = 'room-banner' + (isError ? ' err' : ' ok');
}

function timeAgo(ts) {
  const diff = Math.max(0, Date.now() - Number(ts || 0));
  const seconds = Math.floor(diff / 1000);
  if (seconds < 60) return 'agora';
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} min`;
  const hours = Math.floor(minutes / 60);
  return `${hours} h`;
}

async function api(path, options = {}) {
  const res = await fetch(path, { headers: { 'Content-Type': 'application/json' }, ...options });
  const text = await res.text();
  let data = {};
  try { data = text ? JSON.parse(text) : {}; } catch { data = { error: text }; }
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data;
}

function render(data) {
  state.snapshot = data;
  const room = data.room || {};
  const project = data.project || {};
  document.title = `${project.name || 'webuild'} — sala`;
  $('#roomTitle').textContent = room.title || 'Sala colaborativa';
  toast('Conectado — atualiza sozinho', false);

  const specs = (project.spec_ids || []);
  $('#roomProject').innerHTML = `
    <div class="room-project-name">${esc(project.name || room.project_name || 'projeto')}</div>
    <div class="room-project-summary">${esc(project.summary || room.project_summary || '')}</div>
    ${specs.length ? `<div class="spec-list">${specs.map((id) => `<span class="spec-chip">${esc(id)}</span>`).join('')}</div>` : ''}
  `;

  const gate = data.gate || {};
  const gateBox = $('#roomGate');
  if (gate.passed === true) {
    gateBox.className = 'gate-status ok';
    gateBox.innerHTML = '<b>PRONTO</b><br>o último gate passou';
  } else if (gate.passed === false) {
    gateBox.className = 'gate-status fail';
    gateBox.innerHTML = '<b>AINDA NÃO</b><br>o gate ainda não passou';
  } else {
    gateBox.className = 'gate-status';
    gateBox.textContent = 'não rodado ainda';
  }

  const info = $('#roomInfo');
  info.innerHTML = `
    <div class="info-row"><span class="k">Projeto</span><span class="v">${esc(project.name || room.project_name || '—')}</span></div>
    <div class="info-row"><span class="k">Resumo</span><span class="v">${esc(project.summary || room.project_summary || '—')}</span></div>
    <div class="info-row"><span class="k">Specs</span><span class="v mono">${esc(specs.join(', ') || '—')}</span></div>
    <div class="info-row"><span class="k">Mensagens</span><span class="v">${(data.messages || []).length}</span></div>
    <div class="info-row"><span class="k">Criada há</span><span class="v">${esc(timeAgo(room.created_ms))}</span></div>
  `;

  const messages = data.messages || [];
  const list = $('#roomMessages');
  list.innerHTML = messages.length
    ? messages.map((message) => `
        <div class="room-msg ${esc(message.kind)}">
          <div class="room-msg-head">
            <span class="room-author">${esc(message.author)}</span>
            <span class="room-kind">${esc(message.kind)}</span>
            <span class="room-time">${esc(timeAgo(message.ts_ms))}</span>
          </div>
          <div class="room-msg-text">${esc(message.text)}</div>
        </div>`).join('')
    : '<div class="empty-mini">Nenhuma mensagem ainda. Diga olá e proponha o próximo passo.</div>';
  list.scrollTop = list.scrollHeight;
}

async function refresh() {
  try {
    const data = await api(`/api/room/${roomId}`);
    render(data);
  } catch (error) {
    toast('Sala indisponível: ' + error.message, true);
  }
}

async function send() {
  const name = $('#roomName').value.trim() || 'Convidado';
  const text = $('#roomText').value.trim();
  if (!text) return;
  localStorage.setItem('webuild.guestName', name);
  $('#roomText').value = '';
  try {
    await api(`/api/room/${roomId}/messages`, {
      method: 'POST',
      body: JSON.stringify({ author: name, text }),
    });
    await refresh();
  } catch (error) {
    toast('Não consegui enviar: ' + error.message, true);
  }
}

function bind() {
  const saved = localStorage.getItem('webuild.guestName');
  if (saved) $('#roomName').value = saved;
  $('#roomSend').addEventListener('click', send);
  $('#roomText').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') send();
  });
}

async function init() {
  bind();
  await refresh();
  state.timer = setInterval(refresh, 2500);
}

init();
