'use strict';

/* webuild — interface local. Conversa com o servidor Rust via /api. */

const state = {
  root: '',
  projects: [],
  current: null,
  agentCommand: localStorage.getItem('webuild.agentCommand') || '',
  lastProject: localStorage.getItem('webuild.lastProject') || '',
  busy: false,
};

const $ = (sel) => document.querySelector(sel);

function esc(text) {
  return String(text ?? '').replace(/[&<>"']/g, (c) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  }[c]));
}

function short(text, max = 46) {
  const s = String(text ?? '').replace(/\s+/g, ' ').trim();
  return s.length > max ? s.slice(0, max - 1) + '…' : s;
}

/* ---------- API ---------- */

async function api(path, options = {}) {
  const res = await fetch(path, {
    headers: { 'Content-Type': 'application/json' },
    ...options,
  });
  const text = await res.text();
  let data = {};
  try {
    data = text ? JSON.parse(text) : {};
  } catch (e) {
    data = { error: text };
  }
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data;
}

/* ---------- util ---------- */

let toastTimer = null;
function toast(message, isError = false) {
  const el = $('#toast');
  el.textContent = message;
  el.className = 'toast' + (isError ? ' err' : '');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add('hidden'), 4200);
}

function openModal(id) {
  $('#' + id).classList.remove('hidden');
}

function closeModal(id) {
  $('#' + id).classList.add('hidden');
}

function setBusy(busy) {
  state.busy = busy;
  $('#btnSend').disabled = busy;
  $('#btnSend').textContent = busy ? '...' : 'Enviar';
}

/* ---------- render: projetos ---------- */

function renderProjectList() {
  const list = $('#projectList');
  if (!state.projects.length) {
    list.innerHTML = '<div class="empty-mini">nenhum projeto ainda. Crie o primeiro.</div>';
    return;
  }
  list.innerHTML = state.projects
    .map((p) => {
      const active = state.current && state.current.path === p.path ? ' active' : '';
      const kit = p.kit ? `<span class="pi-kit">${esc(p.kit)}</span>` : '';
      return `<button class="project-item${active}" data-path="${esc(p.path)}" title="${esc(p.summary)}">
        <div class="pi-name">${esc(p.name)}${kit}</div>
        <div class="pi-sub">${esc(short(p.summary, 52))}</div>
      </button>`;
    })
    .join('');
}

/* ---------- render: arquivos e specs ---------- */

function renderFiles() {
  const box = $('#fileTree');
  const files = (state.current && state.current.files) || [];
  if (!files.length) {
    box.innerHTML = '<div class="empty-mini">selecione um projeto</div>';
    return;
  }
  const groups = new Map();
  for (const file of files.slice(0, 420)) {
    const top = file.includes('/') ? file.split('/')[0] : '(raiz)';
    if (!groups.has(top)) groups.set(top, []);
    groups.get(top).push(file);
  }
  const html = [];
  for (const [top, list] of groups) {
    html.push(`<div class="ft-group">${esc(top)}</div>`);
    for (const file of list.slice(0, 40)) {
      const name = file.includes('/') ? file.slice(file.lastIndexOf('/') + 1) : file;
      const icon = /\.md$/.test(file) ? '▤' : /\.rs$|\.ts$|\.js$|\.py$/.test(file) ? '{}' : '·';
      html.push(`<button class="ft-item" data-file="${esc(file)}" title="${esc(file)}">
        <span class="ficon">${icon}</span><span class="fname">${esc(name)}</span>
      </button>`);
    }
    if (list.length > 40) html.push(`<div class="empty-mini">+${list.length - 40} arquivo(s)</div>`);
  }
  box.innerHTML = html.join('');
}

function renderSpecs() {
  const box = $('#specList');
  const ids = (state.current && state.current.spec_ids) || [];
  if (!ids.length) {
    box.innerHTML = '<div class="empty-mini">nenhum ID de spec</div>';
    return;
  }
  box.innerHTML = ids.map((id) => `<span class="spec-chip">${esc(id)}</span>`).join('');
}

/* ---------- render: info do projeto ---------- */

function renderInfo() {
  const box = $('#projectInfo');
  const p = state.current;
  if (!p) {
    box.innerHTML = '<div class="empty-mini">selecione um projeto</div>';
    return;
  }
  const docs = p.docs || {};
  const docIcon = (ok) => (ok ? '✓' : '✗');
  const gate = p.gate || {};
  box.innerHTML = `
    <div class="info-row"><span class="k">Nome</span><span class="v">${esc(p.name)}</span></div>
    <div class="info-row"><span class="k">Resumo</span><span class="v">${esc(p.summary)}</span></div>
    <div class="info-row"><span class="k">Licença</span><span class="v">${esc(p.license)} · ${esc(p.visibility)}</span></div>
    <div class="info-row"><span class="k">Kit</span><span class="v">${p.kit ? esc(p.kit) : '—'}</span></div>
    <div class="info-row"><span class="k">Plataformas</span><span class="v mono">${esc((p.matrix || []).join(', ') || '—')}</span></div>
    <div class="info-row"><span class="k">Gate</span><span class="v mono">${esc(gate.test || '')}</span></div>
    <div class="info-row"><span class="k">Red-proof</span><span class="v">${gate.red_proof ? 'ativo' : 'desativado'}</span></div>
    <div class="info-row"><span class="k">Mapa</span><span class="v mono">${docIcon(docs.como_funciona)} COMO-FUNCIONA · ${docIcon(docs.invariantes)} INVARIANTES · ${docIcon(docs.armadilhas)} ARMADILHAS</span></div>
    <div class="info-row"><span class="k">Pasta</span><span class="v mono">${esc(p.path)}</span></div>
    <div class="info-stats">
      <div class="stat"><b>${(p.spec_ids || []).length}</b><span>specs</span></div>
      <div class="stat"><b>${(p.tests || []).length}</b><span>testes</span></div>
      <div class="stat"><b>${(p.files || []).length}</b><span>arquivos</span></div>
    </div>
  `;
}

/* ---------- chat ---------- */

function welcomeHTML() {
  if (!state.current) {
    return `<div class="welcome">
      <div class="welcome-badge">◈</div>
      <h2>Construa um app descrevendo o problema</h2>
      <p>Crie um projeto novo ou escolha um na lista. A IA escreve código com testes; o gate decide o que está pronto.</p>
      <div class="suggestions">
        <button class="suggestion" data-suggest="Quero um app para organizar minhas tarefas do dia, com quadro e prazos.">App de tarefas</button>
        <button class="suggestion" data-suggest="Quero um app de estúdio de live local com convidados, cenas e transmissão.">Estúdio de live</button>
        <button class="suggestion" data-suggest="Quero um app que corta vídeos longos em clipes verticais com legenda.">Cortes de vídeo</button>
      </div>
    </div>`;
  }
  return `<div class="welcome">
    <div class="welcome-badge">◈</div>
    <h2>O que vamos construir em ${esc(state.current.name)}?</h2>
    <p>Descreva uma mudança, um bug ou uma ideia. O agente propõe teste e código; o gate confere.</p>
    <div class="suggestions">
      <button class="suggestion" data-suggest="Adicione uma nova funcionalidade com teste e spec">Nova funcionalidade</button>
      <button class="suggestion" data-suggest="Encontre o próximo passo do projeto e implemente com teste">Próximo passo</button>
      <button class="suggestion" data-suggest="Explique o projeto e onde eu devo mexer para mudar o comportamento">Explicar o projeto</button>
    </div>
  </div>`;
}

function resetChat() {
  const box = $('#messages');
  box.innerHTML = welcomeHTML();
  box.querySelectorAll('[data-suggest]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const text = btn.getAttribute('data-suggest');
      if (!state.current) {
        $('#newSummary').value = text;
        $('#newName').value = 'meu-app';
        openModal('modalNew');
        return;
      }
      $('#input').value = text;
      $('#input').focus();
    });
  });
  box.scrollTop = 0;
}

function appendMessage(role, text = '') {
  const box = $('#messages');
  const welcome = box.querySelector('.welcome');
  if (welcome) welcome.remove();
  const el = document.createElement('div');
  el.className = `msg ${role}`;
  const avatar = role === 'user' ? 'você' : role === 'agent' ? '◈' : 'ℹ';
  el.innerHTML = `<div class="msg-avatar">${avatar}</div><div class="msg-body"></div>`;
  const body = el.querySelector('.msg-body');
  if (text) body.textContent = text;
  box.appendChild(el);
  box.scrollTop = box.scrollHeight;
  return body;
}

function appendSystem(text) {
  return appendMessage('system', text);
}

function appendAgentLine(body, text, kind = '') {
  const line = document.createElement('div');
  line.className = 'line' + (kind ? ' ' + kind : '');
  line.textContent = text;
  body.appendChild(line);
  const box = $('#messages');
  box.scrollTop = box.scrollHeight;
}

function renderAgentHint() {
  const hint = $('#agentHint');
  if (!hint) return;
  if (state.agentCommand) {
    hint.textContent = `agente: ${short(state.agentCommand, 54)}`;
  } else {
    hint.textContent = 'modo manual — copie o prompt para a sua IA';
  }
}

/* ---------- ações ---------- */

async function loadProjects() {
  const data = await api('/api/projects');
  state.projects = data.projects || [];
  $('#projectCount').textContent = state.projects.length;
  $('#rootPath').value = data.root || state.root;

  const select = $('#projectSelect');
  const options = state.projects
    .map((p) => `<option value="${esc(p.path)}">${esc(p.name)}</option>`)
    .join('');
  select.innerHTML = '<option value="">— sem projeto —</option>' + options;

  const target = state.lastProject || (state.current && state.current.path) || '';
  const found = state.projects.find((p) => p.path === target) || state.projects[0];
  renderProjectList();
  if (found) {
    select.value = found.path;
    await selectProject(found.path);
  } else {
    state.current = null;
    select.value = '';
    $('#btnGate').disabled = true;
    renderFiles();
    renderSpecs();
    renderInfo();
    resetChat();
  }
}

async function selectProject(path) {
  const project = await api('/api/project?path=' + encodeURIComponent(path));
  state.current = project;
  state.lastProject = project.path;
  localStorage.setItem('webuild.lastProject', project.path);

  $('#projectSelect').value = project.path;
  $('#btnGate').disabled = false;
  $('#chatTitle').textContent = project.name;
  $('#chatSub').textContent = project.summary;
  $('#chatMeta').innerHTML = [
    project.kit ? `<span class="badge">kit ${esc(project.kit)}</span>` : '',
    `<span class="badge">${(project.spec_ids || []).length} specs</span>`,
    `<span class="badge">${(project.tests || []).length} testes</span>`,
  ].join('');

  renderProjectList();
  renderFiles();
  renderSpecs();
  renderInfo();
  resetChat();
}

async function refreshCurrent() {
  if (!state.current) return;
  try {
    const project = await api('/api/project?path=' + encodeURIComponent(state.current.path));
    state.current = project;
    renderProjectList();
    renderFiles();
    renderSpecs();
    renderInfo();
    $('#chatMeta').innerHTML = [
      project.kit ? `<span class="badge">kit ${esc(project.kit)}</span>` : '',
      `<span class="badge">${(project.spec_ids || []).length} specs</span>`,
      `<span class="badge">${(project.tests || []).length} testes</span>`,
    ].join('');
  } catch (e) {
    /* silencioso */
  }
}

/* ---------- gate ---------- */

function renderGate(report) {
  const passed = !!report.passed;
  $('#gateStatus').innerHTML = `<div class="gate-banner ${passed ? 'ok' : 'fail'}">
    <b>${passed ? 'PRONTO — passou no gate' : 'AINDA NÃO — corrija o que falhou'}</b>
    ${esc(report.project_name)} · ${report.duration_ms} ms · ${(report.stages || []).filter((s) => s.status === 'pass').length}/${(report.stages || []).length} portas ok
  </div>`;

  const stages = report.stages || [];
  $('#gateStages').innerHTML = stages
    .map((stage) => {
      const output = stage.output
        ? `<details><summary>ver saída</summary><pre>${esc(stage.output)}</pre></details>`
        : '';
      return `<div class="stage ${esc(stage.status)}">
        <div class="stage-head">
          <span>${stage.status === 'pass' ? '✓' : stage.status === 'fail' ? '✗' : stage.status === 'warn' ? '⚠' : '–'}</span>
          <span class="stage-title">${esc(stage.id)} · ${esc(stage.title)}</span>
          <span class="stage-label">${esc(stage.label || stage.status)}</span>
        </div>
        <div class="stage-detail">${esc(stage.detail || '')}</div>
        ${output}
      </div>`;
    })
    .join('');
}

async function runGate(fast = false) {
  if (!state.current) return;
  $('#btnGate').disabled = true;
  $('#gateStatus').innerHTML = '<div class="gate-banner"><b>Rodando gate…</b>testes, spec e prova do vermelho</div>';
  try {
    const report = await api('/api/gate', {
      method: 'POST',
      body: JSON.stringify({ path: state.current.path, fast }),
    });
    renderGate(report);
    await refreshCurrent();
    toast(report.passed ? 'Gate passou: pronto para propor.' : 'Gate ainda não passou — veja os detalhes.', !report.passed);
  } catch (e) {
    $('#gateStatus').innerHTML = `<div class="gate-banner fail"><b>Erro no gate</b>${esc(e.message)}</div>`;
    toast('Erro no gate: ' + e.message, true);
  } finally {
    $('#btnGate').disabled = false;
  }
}

/* ---------- agente / manual ---------- */

async function consumeSSE(response, onEvent) {
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = '';
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    let index;
    while ((index = buffer.indexOf('\n\n')) >= 0) {
      const chunk = buffer.slice(0, index);
      buffer = buffer.slice(index + 2);
      for (const line of chunk.split('\n')) {
        if (line.startsWith('data: ')) {
          const raw = line.slice(6);
          if (raw === '{"type":"end"}') continue;
          try {
            onEvent(JSON.parse(raw));
          } catch (e) {
            /* ignora evento inválido */
          }
        }
      }
    }
  }
}

async function sendMessage() {
  if (state.busy) return;
  if (!state.current) {
    openModal('modalNew');
    return;
  }
  const input = $('#input');
  const text = input.value.trim();
  if (!text) return;
  input.value = '';
  appendMessage('user', text);

  if (state.agentCommand) {
    await runAgent(text);
  } else {
    await manualPrompt(text);
  }
}

async function manualPrompt(text) {
  try {
    const data = await api('/api/prompt', {
      method: 'POST',
      body: JSON.stringify({ path: state.current.path, message: text }),
    });
    $('#promptText').value = data.prompt || '';
    openModal('modalPrompt');
    appendSystem(
      'Modo manual: copie o prompt, cole na sua IA (com a pasta do projeto aberta), deixe ela editar os arquivos e depois clique em "Rodar gate".'
    );
  } catch (e) {
    toast('Falha ao montar o prompt: ' + e.message, true);
  }
}

async function runAgent(text) {
  const body = appendMessage('agent');
  body.innerHTML = '<span class="thinking">agente trabalhando…</span>';
  setBusy(true);
  let exitCode = null;
  try {
    const response = await fetch('/api/agent', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        path: state.current.path,
        message: text,
        command: state.agentCommand,
      }),
    });
    if (!response.ok) {
      const data = await response.text();
      throw new Error(data);
    }
    body.innerHTML = '';
    await consumeSSE(response, (event) => {
      if (event.type === 'line') {
        appendAgentLine(body, event.text, event.stream === 'stderr' ? 'err' : '');
      } else if (event.type === 'error') {
        appendAgentLine(body, 'erro: ' + event.message, 'err');
      } else if (event.type === 'exit') {
        exitCode = event.code;
        appendAgentLine(body, `(agente terminou${event.code === null ? '' : ' com código ' + event.code})`, 'dim');
      }
    });
    if (exitCode === 0) {
      appendSystem('Agente terminou. Rodando o gate automaticamente…');
      await runGate();
    } else {
      appendSystem('O agente terminou sem sucesso. Veja a saída acima ou tente de novo.');
    }
  } catch (e) {
    appendSystem('Falha ao rodar o agente: ' + e.message);
  } finally {
    setBusy(false);
  }
}

/* ---------- arquivo ---------- */

async function openFile(file) {
  if (!state.current) return;
  try {
    const data = await api(
      '/api/file?path=' + encodeURIComponent(state.current.path) + '&file=' + encodeURIComponent(file)
    );
    $('#fileTitle').textContent = file;
    $('#fileContent').textContent = data.content || '';
    openModal('modalFile');
  } catch (e) {
    toast('Não consegui abrir o arquivo: ' + e.message, true);
  }
}

/* ---------- agentes ---------- */

async function refreshAgents() {
  try {
    const data = await api('/api/agents');
    state.detected = data.agents || [];
    if (!state.agentCommand && data.suggested) {
      state.agentCommand = data.suggested;
    }
  } catch (e) {
    state.detected = [];
  }
  renderAgentHint();
}

async function detectAgents() {
  try {
    const data = await api('/api/agents');
    state.detected = data.agents || [];
    const result = $('#detectResult');
    if (state.detected.length) {
      result.textContent = 'encontrado(s): ' + state.detected.map((a) => a.name).join(', ');
      if (!$('#agentCommand').value.trim() && data.suggested) {
        $('#agentCommand').value = data.suggested;
      }
    } else {
      result.textContent = 'nenhum CLI de agente encontrado (modo manual)';
    }
  } catch (e) {
    toast('Falha ao detectar agentes: ' + e.message, true);
  }
}

/* ---------- bind ---------- */

function bind() {
  $('#btnNew').addEventListener('click', () => {
    $('#newName').value = '';
    $('#newSummary').value = '';
    openModal('modalNew');
    setTimeout(() => $('#newName').focus(), 30);
  });

  $('#btnCreate').addEventListener('click', async () => {
    const name = $('#newName').value.trim() || 'meu-app';
    const summary = $('#newSummary').value.trim() || 'Um app criado com webuild.';
    const btn = $('#btnCreate');
    btn.disabled = true;
    try {
      const data = await api('/api/projects', {
        method: 'POST',
        body: JSON.stringify({ name, summary }),
      });
      state.lastProject = data.path;
      closeModal('modalNew');
      toast('Projeto criado: ' + name);
      await loadProjects();
      if (data.git_warning) toast('Aviso de git: ' + short(data.git_warning, 90), true);
    } catch (e) {
      toast('Não consegui criar: ' + e.message, true);
    } finally {
      btn.disabled = false;
    }
  });

  $('#btnGate').addEventListener('click', () => runGate(false));
  $('#btnSend').addEventListener('click', sendMessage);

  $('#input').addEventListener('keydown', (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
      event.preventDefault();
      sendMessage();
    }
  });

  $('#btnSettings').addEventListener('click', () => {
    $('#agentCommand').value = state.agentCommand || '';
    $('#rootPath').value = state.root;
    $('#detectResult').textContent = state.detected.length
      ? 'detectado(s): ' + state.detected.map((a) => a.name).join(', ')
      : 'nenhum agente detectado';
    openModal('modalSettings');
  });

  $('#btnSaveSettings').addEventListener('click', () => {
    state.agentCommand = $('#agentCommand').value.trim();
    if (state.agentCommand) {
      localStorage.setItem('webuild.agentCommand', state.agentCommand);
    } else {
      localStorage.removeItem('webuild.agentCommand');
    }
    renderAgentHint();
    closeModal('modalSettings');
    toast(state.agentCommand ? 'Agente salvo.' : 'Modo manual ativado.');
  });

  $('#btnDetect').addEventListener('click', detectAgents);

  $('#btnCopyPrompt').addEventListener('click', async () => {
    const text = $('#promptText').value;
    try {
      await navigator.clipboard.writeText(text);
      toast('Prompt copiado.');
    } catch (e) {
      const area = $('#promptText');
      area.focus();
      area.select();
      document.execCommand('copy');
      toast('Prompt copiado.');
    }
  });

  document.querySelectorAll('[data-close]').forEach((btn) => {
    btn.addEventListener('click', () => closeModal(btn.getAttribute('data-close')));
  });

  document.querySelectorAll('.modal').forEach((modal) => {
    modal.addEventListener('click', (event) => {
      if (event.target === modal) closeModal(modal.id);
    });
  });

  document.querySelectorAll('.tab').forEach((tab) => {
    tab.addEventListener('click', () => {
      document.querySelectorAll('.tab').forEach((t) => t.classList.remove('active'));
      tab.classList.add('active');
      const name = tab.getAttribute('data-tab');
      $('#panel-gate').classList.toggle('hidden', name !== 'gate');
      $('#panel-info').classList.toggle('hidden', name !== 'info');
    });
  });

  $('#projectSelect').addEventListener('change', async (event) => {
    const path = event.target.value;
    if (!path) {
      state.current = null;
      state.lastProject = '';
      localStorage.removeItem('webuild.lastProject');
      $('#btnGate').disabled = true;
      $('#chatTitle').textContent = 'Vamos construir';
      $('#chatSub').textContent = 'Descreva o app que você quer criar.';
      $('#chatMeta').innerHTML = '';
      renderFiles();
      renderSpecs();
      renderInfo();
      resetChat();
      return;
    }
    try {
      await selectProject(path);
    } catch (e) {
      toast('Não consegui abrir o projeto: ' + e.message, true);
    }
  });

  $('#projectList').addEventListener('click', async (event) => {
    const item = event.target.closest('[data-path]');
    if (!item) return;
    try {
      await selectProject(item.getAttribute('data-path'));
    } catch (e) {
      toast('Não consegui abrir o projeto: ' + e.message, true);
    }
  });

  $('#fileTree').addEventListener('click', (event) => {
    const item = event.target.closest('[data-file]');
    if (item) openFile(item.getAttribute('data-file'));
  });

  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      document.querySelectorAll('.modal:not(.hidden)').forEach((m) => closeModal(m.id));
    }
  });
}

/* ---------- start ---------- */

async function init() {
  bind();
  renderChatEmpty();
  try {
    const health = await api('/api/health');
    state.root = health.root;
    $('#serverInfo').textContent = 'local · v' + health.version;
    $('#serverDot').classList.add('ok');
    $('#rootPath').value = health.root;
    await refreshAgents();
    await loadProjects();
  } catch (e) {
    $('#serverInfo').textContent = 'servidor offline';
    toast('Falha ao falar com o servidor: ' + e.message, true);
  }
}

function renderChatEmpty() {
  resetChat();
}

init();
