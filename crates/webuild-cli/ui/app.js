'use strict';

/* webuild — interface local: projetos, gate, motores de IA e salas colaborativas. */

const state = {
  root: '',
  projects: [],
  current: null,
  engines: [],
  activeEngine: '',
  agents: [],
  team: [],
  specialistId: localStorage.getItem('webuild.specialist') || 'maestro',
  fun: localStorage.getItem('webuild.fun') !== '0',
  userName: localStorage.getItem('webuild.userName') || '',
  share: { active: false, room_id: null, room_url: null, tunnel_url: null, cloudflared: false },
  roomLastId: 0,
  roomTimer: null,
  flyout: null,
  busy: false,
};

const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => Array.from(document.querySelectorAll(sel));

function esc(text) {
  return String(text ?? '').replace(/[&<>"']/g, (c) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  }[c]));
}

function short(text, max = 52) {
  const value = String(text ?? '').replace(/\s+/g, ' ').trim();
  return value.length > max ? value.slice(0, max - 1) + '…' : value;
}

/* ---------------- API ---------------- */

function uiLang() {
  return window.WEBUILD_LANG || 'pt-BR';
}

const TR = (text) => (window.TR ? window.TR(text) : text);
const TRV = (text, vars) => (window.TRV ? window.TRV(text, vars) : text);
const track = (name, params) => {
  if (window.webuildTrack) {
    try { window.webuildTrack(name, params); } catch { /* nunca quebra o app */ }
  }
};

async function api(path, options = {}) {
  let finalPath = path;
  let finalOptions = { ...options };
  const method = (options.method || 'GET').toUpperCase();
  if (method === 'GET' && !/[?&]lang=/.test(path)) {
    finalPath = path + (path.includes('?') ? '&' : '?') + 'lang=' + encodeURIComponent(uiLang());
  } else if (typeof options.body === 'string') {
    try {
      const payload = JSON.parse(options.body);
      if (payload && typeof payload === 'object' && !Array.isArray(payload) && !payload.lang) {
        payload.lang = uiLang();
        finalOptions = { ...options, body: JSON.stringify(payload) };
      }
    } catch { /* corpo não-JSON */ }
  }
  const res = await fetch(finalPath, {
    ...finalOptions,
    headers: { 'Content-Type': 'application/json', ...(options.headers || {}) },
  });
  const text = await res.text();
  let data = {};
  try { data = text ? JSON.parse(text) : {}; } catch { data = { error: text }; }
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data;
}

/* ---------------- util ---------------- */

let toastTimer = null;
function toast(message, isError = false) {
  const el = $('#toast');
  el.textContent = message;
  el.className = 'toast' + (isError ? ' err' : '');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add('hidden'), 4200);
}

function openModal(id) { $('#' + id).classList.remove('hidden'); }
function closeModal(id) { $('#' + id).classList.add('hidden'); }

function setBusy(busy) {
  state.busy = busy;
  $('#btnSend').disabled = busy;
  $('#btnSend').textContent = busy ? '...' : 'Enviar';
}

/* ---------------- motores ---------------- */

function activeEngine() {
  return state.engines.find((engine) => engine.id === state.activeEngine)
    || state.engines.find((engine) => engine.active)
    || state.engines[0]
    || null;
}

/* ---------------- equipe ---------------- */

function currentSpecialist() {
  return state.team.find((specialist) => specialist.id === state.specialistId)
    || state.team[0]
    || null;
}

async function loadTeam() {
  try {
    const data = await api('/api/team');
    state.team = data.specialists || [];
    if (!state.team.some((specialist) => specialist.id === state.specialistId)) {
      state.specialistId = data.default || (state.team[0] && state.team[0].id) || 'maestro';
    }
    renderTeamBar();
    renderTeamCards();
    if (state.flyout === 'team') renderTeamFlyout();
    updateComposerHint();
  } catch (error) {
    console.warn('equipe indisponível', error);
  }
}

function renderTeamBar() {
  const bar = $('#teamBar');
  if (!bar) return;
  const current = currentSpecialist();
  bar.innerHTML = state.team.map((specialist) => `
    <button class="team-chip${current && specialist.id === current.id ? ' active' : ''}"
      data-specialist="${esc(specialist.id)}"
      style="--team-color: ${esc(specialist.color)}"
      title="${esc(TR(specialist.name))} — ${esc(TR(specialist.area))}: ${esc(TR(specialist.tagline))}">
      <span class="team-emoji">${specialist.emoji}</span>
      <span class="team-name">${esc(TR(specialist.name))}</span>
    </button>`).join('')
    + `<button class="team-chip team-more" id="btnTeamMore">✚ ${esc(TR('personalizar'))}</button>`;
}

function renderTeamCards() {
  const box = $('#teamCards');
  if (!box) return;
  const current = currentSpecialist();
  box.innerHTML = state.team.map((specialist) => `
    <button class="team-card${current && specialist.id === current.id ? ' active' : ''}"
      data-team-select="${esc(specialist.id)}"
      style="--team-color: ${esc(specialist.color)}">
      <div class="team-card-emoji">${specialist.emoji}</div>
      <div class="team-card-name">${esc(TR(specialist.name))}</div>
      <div class="team-card-area">${esc(TR(specialist.area))}</div>
      <div class="team-card-tagline">${esc(TR(specialist.tagline))}</div>
      ${current && specialist.id === current.id ? `<div class="team-card-badge">${esc(TR('no comando'))}</div>` : ''}
    </button>`).join('');
}

function selectSpecialist(id) {
  if (!state.team.some((specialist) => specialist.id === id)) return;
  state.specialistId = id;
  localStorage.setItem('webuild.specialist', id);
  renderTeamBar();
  renderTeamCards();
  updateComposerHint();
  const specialist = currentSpecialist();
  toast(`${specialist.emoji} ${TR(specialist.name)} ${TR('assumiu')}.`);
  if (state.current) resetChat();
  renderChatMeta();
}

function updateComposerHint() {
  const hint = $('#agentHint');
  if (!hint) return;
  const specialist = currentSpecialist();
  const engine = activeEngine();
  const team = specialist ? `${specialist.emoji} ${TR(specialist.name)}` : TR('equipe');
  if (!engine) {
    hint.textContent = TRV('{team} · configure sua IA ✨', { team });
    return;
  }
  hint.textContent = `${team} · ${engine.label}${engine.ready ? '' : ` · ${TR('configurar')}`}`;
}

function openTeamModal() {
  $('#userName').value = state.userName || '';
  $('#funToggle').checked = state.fun;
  renderTeamCards();
  openModal('modalTeam');
}

function saveTeamPrefs() {
  state.userName = $('#userName').value.trim();
  state.fun = $('#funToggle').checked;
  localStorage.setItem('webuild.userName', state.userName);
  localStorage.setItem('webuild.fun', state.fun ? '1' : '0');
  renderTeamCards();
  updateComposerHint();
  closeModal('modalTeam');
  if (state.current) resetChat();
  toast('Preferências salvas.');
}

/* ---------------- barra lateral compacta ---------------- */

const FLYOUT_TITLES = {
  projects: 'Projetos',
  files: 'Arquivos',
  specs: 'Especificações',
  team: 'Equipe',
};

function openFlyout(name) {
  if (state.flyout === name) { closeFlyout(); return; }
  state.flyout = name;
  $$('.rail-btn[data-panel]').forEach((button) => {
    button.classList.toggle('active', button.getAttribute('data-panel') === name);
  });
  const title = $('#flyoutTitle');
  if (title) title.textContent = FLYOUT_TITLES[name] || 'Painel';
  $$('.flyout-panel').forEach((panel) => {
    panel.classList.toggle('hidden', panel.getAttribute('data-flyout') !== name);
  });
  $('#layout').classList.add('flyout-open');
  if (name === 'team') renderTeamFlyout();
}

function closeFlyout() {
  state.flyout = null;
  $('#layout').classList.remove('flyout-open');
  $$('.rail-btn[data-panel]').forEach((button) => button.classList.remove('active'));
}

function renderTeamFlyout() {
  const box = $('#teamFlyout');
  if (!box) return;
  const current = currentSpecialist();
  box.innerHTML = state.team.map((specialist) => `
    <button class="team-flyout-item${current && specialist.id === current.id ? ' active' : ''}"
      data-flyout-specialist="${esc(specialist.id)}"
      style="--team-color: ${esc(specialist.color)}">
      <span class="team-emoji">${specialist.emoji}</span>
      <span class="team-flyout-text"><b>${esc(specialist.name)}</b><small>${esc(specialist.area)}</small></span>
      ${current && specialist.id === current.id ? '<span class="pill">no comando</span>' : ''}
    </button>`).join('');
}

function renderEngineSelect() {
  const select = $('#engineSelect');
  const current = activeEngine();
  select.innerHTML = state.engines
    .map((engine) => `<option value="${esc(engine.id)}"${engine.id === (current && current.id) ? ' selected' : ''}>${esc(engine.label)}</option>`)
    .join('');
  updateComposerHint();
}

async function loadSettings() {
  try {
    const data = await api('/api/settings');
    state.engines = data.engines || [];
    state.activeEngine = data.active || '';
    renderEngineSelect();
  } catch (error) {
    toast('Não consegui carregar os motores: ' + error.message, true);
  }
}

async function setActiveEngine(id) {
  try {
    await api('/api/settings', { method: 'POST', body: JSON.stringify({ active: id }) });
    state.activeEngine = id;
    renderEngineSelect();
    toast('Motor ativo: ' + (activeEngine() || {}).label);
  } catch (error) {
    toast('Não consegui trocar o motor: ' + error.message, true);
  }
}

function engineCardsHTML() {
  return state.engines.map((engine) => {
    const cli = engine.kind === 'cli';
    const keyPlaceholder = engine.has_key
      ? `chave configurada (${engine.key_hint || '••••'})`
      : 'cole a chave aqui';
    return `<div class="engine-card" data-engine="${esc(engine.id)}">
      <div class="engine-card-head">
        <span class="engine-title">${esc(engine.label)}</span>
        <span class="badge">${cli ? 'CLI' : 'API'}</span>
        <span class="engine-ready ${engine.ready ? 'ok' : 'off'}">${engine.ready ? 'pronto' : 'configurar'}</span>
      </div>
      <div class="engine-grid">
        <label class="field">Modelo
          <input class="input mono" data-field="model" value="${esc(engine.model)}" placeholder="modelo" autocomplete="off">
        </label>
        <label class="field">Base URL
          <input class="input mono" data-field="base_url" value="${esc(engine.base_url)}" placeholder="https://..." autocomplete="off">
        </label>
      </div>
      ${cli
        ? `<label class="field">Comando do agente
             <input class="input mono" data-field="command" value="${esc(engine.command)}" placeholder='claude -p "{prompt}"' autocomplete="off">
           </label>`
        : `<label class="field">Chave da API
             <input class="input mono" data-field="api_key" type="password" value="" placeholder="${esc(keyPlaceholder)}" autocomplete="off">
           </label>
           ${engine.has_key ? `<label class="check"><input type="checkbox" data-field="clear_key"> limpar chave salva</label>` : ''}`}
      <div class="engine-card-actions">
        <button class="btn ghost small" data-use="${esc(engine.id)}">Usar este motor</button>
      </div>
    </div>`;
  }).join('');
}

function renderEngineCards() {
  $('#engineList').innerHTML = engineCardsHTML() || '<div class="empty-mini">nenhum motor</div>';
}

function readEngineCards() {
  const engines = [];
  $$('.engine-card').forEach((card) => {
    const id = card.getAttribute('data-engine');
    const get = (field) => {
      const input = card.querySelector(`[data-field="${field}"]`);
      return input ? input.value.trim() : '';
    };
    const clear = card.querySelector('[data-field="clear_key"]');
    engines.push({
      id,
      model: get('model'),
      base_url: get('base_url'),
      command: get('command'),
      api_key: get('api_key'),
      clear_key: !!(clear && clear.checked),
    });
  });
  return engines;
}

async function saveSettings() {
  try {
    const engines = readEngineCards();
    await api('/api/settings', {
      method: 'POST',
      body: JSON.stringify({ engines, active: state.activeEngine }),
    });
    await loadSettings();
    closeModal('modalSettings');
    toast('Motores salvos.');
  } catch (error) {
    toast('Não consegui salvar: ' + error.message, true);
  }
}

async function detectAgents() {
  try {
    const data = await api('/api/agents');
    state.agents = data.agents || [];
    const result = $('#detectResult');
    if (state.agents.length) {
      result.textContent = 'encontrado(s): ' + state.agents.map((agent) => agent.name).join(', ');
      const cli = state.engines.find((engine) => engine.kind === 'cli');
      const input = document.querySelector('.engine-card [data-field="command"]');
      if (cli && input && !input.value.trim() && data.suggested) {
        input.value = data.suggested;
      }
    } else {
      result.textContent = 'nenhum CLI encontrado — use um motor por API';
    }
  } catch (error) {
    toast('Falha ao detectar agentes: ' + error.message, true);
  }
}

/* ---------------- projetos ---------------- */

function renderProjectList() {
  const list = $('#projectList');
  if (!state.projects.length) {
    list.innerHTML = '<div class="empty-mini">nenhum projeto ainda. Crie o primeiro.</div>';
    return;
  }
  list.innerHTML = state.projects.map((project) => {
    const active = state.current && state.current.path === project.path ? ' active' : '';
    const kit = project.kit ? `<span class="pi-kit">${esc(project.kit)}</span>` : '';
    return `<button class="project-item${active}" data-path="${esc(project.path)}" title="${esc(project.summary)}">
      <div class="pi-name">${esc(project.name)}${kit}</div>
      <div class="pi-sub">${esc(short(project.summary))}</div>
    </button>`;
  }).join('');
}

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
      const icon = /\.md$/.test(file) ? '▤' : /\.(rs|ts|js|py|toml)$/.test(file) ? '{}' : '·';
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
  box.innerHTML = ids.length
    ? ids.map((id) => `<span class="spec-chip">${esc(id)}</span>`).join('')
    : '<div class="empty-mini">nenhum ID de spec</div>';
}

function renderInfo() {
  const box = $('#projectInfo');
  const project = state.current;
  if (!project) {
    box.innerHTML = '<div class="empty-mini">selecione um projeto</div>';
    return;
  }
  const docs = project.docs || {};
  const docIcon = (ok) => (ok ? '✓' : '✗');
  const gate = project.gate || {};
  box.innerHTML = `
    <div class="info-row"><span class="k">Nome</span><span class="v">${esc(project.name)}</span></div>
    <div class="info-row"><span class="k">Resumo</span><span class="v">${esc(project.summary)}</span></div>
    <div class="info-row"><span class="k">Licença</span><span class="v">${esc(project.license)} · ${esc(project.visibility)}</span></div>
    <div class="info-row"><span class="k">Kit</span><span class="v">${project.kit ? esc(project.kit) : '—'}</span></div>
    <div class="info-row"><span class="k">Plataformas</span><span class="v mono">${esc((project.matrix || []).join(', ') || '—')}</span></div>
    <div class="info-row"><span class="k">Gate</span><span class="v mono">${esc(gate.test || '')}</span></div>
    <div class="info-row"><span class="k">Mapa</span><span class="v mono">${docIcon(docs.como_funciona)} COMO-FUNCIONA · ${docIcon(docs.invariantes)} INVARIANTES · ${docIcon(docs.armadilhas)} ARMADILHAS</span></div>
    <div class="info-row"><span class="k">Pasta</span><span class="v mono">${esc(project.path)}</span></div>
    <div class="info-stats">
      <div class="stat"><b>${(project.spec_ids || []).length}</b><span>specs</span></div>
      <div class="stat"><b>${(project.tests || []).length}</b><span>testes</span></div>
      <div class="stat"><b>${(project.files || []).length}</b><span>arquivos</span></div>
    </div>`;
}

/* ---------------- chat ---------------- */

function welcomeHTML() {
  const specialist = currentSpecialist();
  const emoji = specialist ? specialist.emoji : '◈';
  const name = specialist ? TR(specialist.name) : 'webuild';
  const area = specialist ? TR(specialist.area) : TR('construção');
  const tagline = specialist ? TR(specialist.tagline) : '';
  const nick = state.userName.trim() ? `, ${state.userName.trim()}` : '';
  const hello = state.fun
    ? TRV('E aí{nick}!', { nick })
    : TRV('Olá{nick}.', { nick });
  const intro = TRV('Aqui é o {emoji} {name}, especialista em {area}. {tagline}', {
    emoji, name, area, tagline,
  });

  if (!state.current) {
    return `<div class="welcome">
      <div class="welcome-badge">${emoji}</div>
      <h2>${esc(hello)} ${esc(TRV('{name} na área.', { name }))}</h2>
      <p>${esc(intro)} ${esc(TR('Crie um projeto novo ou escolha um na lista. A IA escreve código com testes; o gate decide o que está pronto.'))}</p>
      <div class="suggestions">
        <button class="suggestion" data-suggest="Quero um app para organizar minhas tarefas do dia, com quadro e prazos.">${esc(TR('App de tarefas'))}</button>
        <button class="suggestion" data-suggest="Quero um app de estúdio de live local com convidados, cenas e transmissão.">${esc(TR('Estúdio de live'))}</button>
        <button class="suggestion" data-suggest="Quero um app que corta vídeos longos em clipes verticais com legenda.">${esc(TR('Cortes de vídeo'))}</button>
      </div>
    </div>`;
  }
  return `<div class="welcome">
    <div class="welcome-badge">${emoji}</div>
    <h2>${esc(hello)} ${esc(TRV('O que vamos construir em {project}?', { project: state.current.name }))}</h2>
    <p>${esc(intro)} ${esc(TR('Descreva uma mudança, um bug ou uma ideia: o motor propõe teste e código, e o gate confere.'))}</p>
    <div class="suggestions">
      <button class="suggestion" data-suggest="Adicione uma nova funcionalidade com teste e spec">${esc(TR('Nova funcionalidade'))}</button>
      <button class="suggestion" data-suggest="Encontre o próximo passo do projeto e implemente com teste">${esc(TR('Próximo passo'))}</button>
      <button class="suggestion" data-suggest="Explique o projeto e onde eu devo mexer para mudar o comportamento">${esc(TR('Explicar o projeto'))}</button>
    </div>
  </div>`;
}

function resetChat() {
  const box = $('#messages');
  box.innerHTML = welcomeHTML();
  $$('[data-suggest]').forEach((button) => {
    button.addEventListener('click', () => {
      const text = button.getAttribute('data-suggest');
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
}

function appendMessage(role, text = '') {
  const box = $('#messages');
  const welcome = box.querySelector('.welcome');
  if (welcome) welcome.remove();
  const specialist = currentSpecialist();
  const el = document.createElement('div');
  el.className = `msg ${role}`;
  const avatar = role === 'user' ? 'você' : role === 'agent' ? (specialist ? specialist.emoji : '◈') : 'ℹ';
  el.innerHTML = `<div class="msg-avatar">${avatar}</div><div class="msg-body"></div>`;
  const body = el.querySelector('.msg-body');
  if (role === 'agent' && specialist) {
    el.style.setProperty('--agent-color', specialist.color);
    body.style.borderColor = specialist.color + '55';
    el.title = `${specialist.name} — ${specialist.area}`;
  }
  if (text) body.textContent = text;
  box.appendChild(el);
  box.scrollTop = box.scrollHeight;
  return body;
}

function appendSystem(text) { return appendMessage('system', text); }

function appendAgentLine(body, text, kind = '') {
  const line = document.createElement('div');
  line.className = 'line' + (kind ? ' ' + kind : '');
  line.textContent = text;
  body.appendChild(line);
  const box = $('#messages');
  box.scrollTop = box.scrollHeight;
}

function appendSubLine(body, event) {
  const line = document.createElement('div');
  line.className = 'line sub';
  line.style.setProperty('--team-color', event.color || '#8fa0b5');
  line.textContent = `${event.emoji || '🎭'} ${event.specialist} ${event.state}: ${event.text}`;
  body.appendChild(line);
  const box = $('#messages');
  box.scrollTop = box.scrollHeight;
}

function renderChatMeta() {
  const project = state.current;
  if (!project) { $('#chatMeta').innerHTML = ''; return; }
  const specialist = currentSpecialist();
  const badges = [];
  if (specialist) {
    badges.push(`<span class="badge" style="border-color:${esc(specialist.color)}66;color:${esc(specialist.color)}">${specialist.emoji} ${esc(specialist.name)}</span>`);
  }
  if (state.share.active && state.share.room_url) {
    badges.push('<span class="badge share" id="badgeShare">sala pública ativa</span>');
  }
  $('#chatMeta').innerHTML = badges.join('');
}

/* ---------------- carregar projeto ---------------- */

async function loadProjects() {
  const data = await api('/api/projects');
  state.projects = data.projects || [];
  $('#projectCount').textContent = state.projects.length;
  $('#rootPath').value = data.root || state.root;

  const select = $('#projectSelect');
  select.innerHTML = '<option value="">— sem projeto —</option>' + state.projects
    .map((project) => `<option value="${esc(project.path)}">${esc(project.name)}</option>`)
    .join('');

  const found = state.projects[0];
  renderProjectList();
  if (found) {
    select.value = found.path;
    await selectProject(found.path);
  } else {
    state.current = null;
    select.value = '';
    $('#btnGate').disabled = true;
    renderFiles(); renderSpecs(); renderInfo(); resetChat(); renderChatMeta();
  }
}

async function selectProject(path) {
  const project = await api('/api/project?path=' + encodeURIComponent(path));
  state.current = project;
  $('#projectSelect').value = project.path;
  $('#btnGate').disabled = false;
  $('#chatTitle').textContent = project.name;
  $('#chatSub').textContent = project.summary;
  renderProjectList();
  renderFiles(); renderSpecs(); renderInfo(); renderChatMeta(); resetChat();
}

async function refreshCurrent() {
  if (!state.current) return;
  try {
    const project = await api('/api/project?path=' + encodeURIComponent(state.current.path));
    state.current = project;
    renderProjectList(); renderFiles(); renderSpecs(); renderInfo(); renderChatMeta();
  } catch { /* silencioso */ }
}

/* ---------------- gate ---------------- */

function renderGate(report) {
  const passed = !!report.passed;
  const passCount = (report.stages || []).filter((s) => s.status === 'pass').length;
  const total = (report.stages || []).length;
  $('#gateStatus').innerHTML = `<div class="gate-banner ${passed ? 'ok' : 'fail'}">
    <b>${esc(passed ? TR('PRONTO — passou no gate') : TR('AINDA NÃO — corrija o que falhou'))}</b>
    ${esc(report.project_name)} · ${report.duration_ms} ms · ${esc(TRV('{ok}/{total} portas ok', { ok: passCount, total }))}
  </div>`;
  $('#gateStages').innerHTML = (report.stages || []).map((stage) => {
    const output = stage.output
      ? `<details><summary>${esc(TR('ver saída'))}</summary><pre>${esc(stage.output)}</pre></details>`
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
  }).join('');
}

async function runGate(fast = false) {
  if (!state.current) return;
  $('#btnGate').disabled = true;
  $('#gateStatus').innerHTML = `<div class="gate-banner"><b>${esc(TR('Rodando gate…'))}</b>${esc(TR('testes, spec e prova do vermelho'))}</div>`;
  try {
    const report = await api('/api/gate', {
      method: 'POST',
      body: JSON.stringify({ path: state.current.path, fast }),
    });
    renderGate(report);
    track('gate_run', { passed: !!report.passed, stages: (report.stages || []).length });
    await refreshCurrent();
    if (state.share.active && state.share.room_id) {
      try {
        await api('/api/room/' + state.share.room_id + '/gate', { method: 'POST', body: '{}' });
      } catch { /* canal opcional */ }
    }
    toast(report.passed ? TR('Gate passou: pronto para propor.') : TR('Gate ainda não passou — veja os detalhes.'), !report.passed);
  } catch (error) {
    $('#gateStatus').innerHTML = `<div class="gate-banner fail"><b>${esc(TR('Erro no gate'))}</b>${esc(error.message)}</div>`;
    toast(TR('Erro no gate') + ': ' + error.message, true);
  } finally {
    $('#btnGate').disabled = false;
  }
}

/* ---------------- streaming ---------------- */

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
        if (!line.startsWith('data: ')) continue;
        const raw = line.slice(6);
        if (raw === '{"type":"end"}') continue;
        try { onEvent(JSON.parse(raw)); } catch { /* ignora */ }
      }
    }
  }
}

async function sendMessage() {
  if (state.busy) return;
  if (!state.current) { openModal('modalNew'); return; }
  const input = $('#input');
  const text = input.value.trim();
  if (!text) return;
  input.value = '';
  appendMessage('user', text);

  const engine = activeEngine();
  if (!engine) { await manualPrompt(text); return; }
  if (engine.kind === 'cli') {
    if (!engine.command) { await manualPrompt(text); return; }
    await runCliAgent(text, engine);
    return;
  }
  if (!engine.ready) {
    appendSystem(`O motor ${engine.label} ainda não está pronto. Abra Configurações e informe a chave da API.`);
    openModal('modalSettings');
    return;
  }
  await runApiEngine(text, engine);
}

async function manualPrompt(text) {
  try {
    const data = await api('/api/prompt', {
      method: 'POST',
      body: JSON.stringify({
        path: state.current.path,
        message: text,
        specialist: state.specialistId,
        fun: state.fun,
        user_name: state.userName || null,
      }),
    });
    $('#promptText').value = data.prompt || '';
    openModal('modalPrompt');
    appendSystem('Modo manual: copie o prompt, cole na sua IA (com a pasta do projeto aberta), deixe ela editar os arquivos e depois clique em "Rodar gate".');
  } catch (error) {
    toast('Falha ao montar o prompt: ' + error.message, true);
  }
}

async function runApiEngine(text, engine) {
  const body = appendMessage('agent');
  body.innerHTML = '<span class="thinking">motor trabalhando…</span>';
  setBusy(true);
  let finished = false;
  try {
    const response = await fetch('/api/chat', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        path: state.current.path,
        message: text,
        engine_id: engine.id,
        specialist: state.specialistId,
        fun: state.fun,
        user_name: state.userName || null,
        room_id: state.share.active ? state.share.room_id : null,
      }),
    });
    if (!response.ok) throw new Error(await response.text());
    body.innerHTML = '';
    await consumeSSE(response, (event) => {
      if (event.type === 'status') appendAgentLine(body, '· ' + event.text, 'dim');
      else if (event.type === 'assistant') appendAgentLine(body, event.text);
      else if (event.type === 'sub') appendSubLine(body, event);
      else if (event.type === 'tool') appendAgentLine(body, `🔧 ${event.name}: ${event.detail}`, event.ok ? 'ok' : 'err');
      else if (event.type === 'gate') appendAgentLine(body, event.passed ? '✓ gate passou' : '✗ gate não passou', event.passed ? 'ok' : 'err');
      else if (event.type === 'error') appendAgentLine(body, 'erro: ' + event.message, 'err');
      else if (event.type === 'done') {
        finished = true;
        appendAgentLine(body, '(motor concluiu)', 'dim');
      }
    });
    if (finished) {
      appendSystem('Motor concluiu. Rodando o gate automaticamente…');
      await runGate();
    } else {
      appendSystem('O motor não concluiu. Veja a saída acima.');
    }
  } catch (error) {
    appendSystem('Falha no motor: ' + error.message);
  } finally {
    setBusy(false);
  }
}

async function runCliAgent(text, engine) {
  const body = appendMessage('agent');
  body.innerHTML = '<span class="thinking">agente CLI trabalhando…</span>';
  setBusy(true);
  let exitCode = null;
  try {
    const response = await fetch('/api/agent', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        path: state.current.path,
        message: text,
        command: engine.command,
        specialist: state.specialistId,
        fun: state.fun,
        user_name: state.userName || null,
        room_id: state.share.active ? state.share.room_id : null,
      }),
    });
    if (!response.ok) throw new Error(await response.text());
    body.innerHTML = '';
    await consumeSSE(response, (event) => {
      if (event.type === 'line') appendAgentLine(body, event.text, event.stream === 'stderr' ? 'err' : '');
      else if (event.type === 'error') appendAgentLine(body, 'erro: ' + event.message, 'err');
      else if (event.type === 'exit') {
        exitCode = event.code;
        appendAgentLine(body, `(agente terminou${event.code === null ? '' : ' com código ' + event.code})`, 'dim');
      }
    });
    if (exitCode === 0) {
      appendSystem('Agente terminou. Rodando o gate automaticamente…');
      await runGate();
    } else {
      appendSystem('O agente terminou sem sucesso. Veja a saída acima.');
    }
  } catch (error) {
    appendSystem('Falha ao rodar o agente: ' + error.message);
  } finally {
    setBusy(false);
  }
}

/* ---------------- arquivo ---------------- */

async function openFile(file) {
  if (!state.current) return;
  try {
    const data = await api('/api/file?path=' + encodeURIComponent(state.current.path) + '&file=' + encodeURIComponent(file));
    $('#fileTitle').textContent = file;
    $('#fileContent').textContent = data.content || '';
    openModal('modalFile');
  } catch (error) {
    toast('Não consegui abrir o arquivo: ' + error.message, true);
  }
}

/* ---------------- compartilhar / sala ---------------- */

function renderShare() {
  const box = $('#shareBody');
  const share = state.share;
  if (share.active && share.room_url) {
    box.innerHTML = `
      <div class="share-live">
        <span class="dot ok"></span>
        <b>Link público ativo</b> <span class="hint">temporário, pelo túnel Cloudflare</span>
      </div>
      <div class="share-link">
        <input class="input mono" id="shareUrl" readonly value="${esc(share.room_url)}">
        <button class="btn ghost" id="btnCopyShare">Copiar</button>
      </div>
      <p class="hint">Quem abrir o link vê a sala: projeto, mensagens e status do gate. Configurações, chaves e arquivos ficam bloqueados.</p>
      <div class="row">
        <a class="btn ghost" href="${esc(share.room_url)}" target="_blank" rel="noopener">Abrir sala</a>
        <span class="hint">${share.room_id ? 'sala ' + esc(share.room_id) : ''}</span>
      </div>`;
    $('#btnShareStart').classList.add('hidden');
    $('#btnShareStop').classList.remove('hidden');
    const copy = $('#btnCopyShare');
    if (copy) copy.addEventListener('click', async () => {
      try { await navigator.clipboard.writeText(share.room_url); toast('Link copiado.'); }
      catch { const input = $('#shareUrl'); input.select(); document.execCommand('copy'); toast('Link copiado.'); }
    });
  } else {
    const noTunnel = !share.cloudflared;
    box.innerHTML = `
      <div class="share-off">
        <p>Nenhum link ativo. Crie uma sala pública temporária para outra pessoa acompanhar a construção e colaborar.</p>
        ${noTunnel
          ? '<p class="hint">⚠ cloudflared não encontrado. Baixe em developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads e coloque em ~/.webuild/bin/.</p>'
          : '<p class="hint">O túnel Cloudflare é criado sob demanda e encerrado quando você clicar em "Encerrar link".</p>'}
      </div>`;
    $('#btnShareStart').classList.remove('hidden');
    $('#btnShareStop').classList.add('hidden');
    $('#btnShareStart').disabled = noTunnel || !state.current;
  }
}

async function refreshShare() {
  try {
    const data = await api('/api/share');
    state.share = {
      active: !!data.active,
      room_id: data.room_id || null,
      room_url: data.room_url || null,
      tunnel_url: data.tunnel_url || null,
      cloudflared: !!data.cloudflared,
    };
    renderShare();
    renderChatMeta();
    if (state.share.active) startRoomPolling();
  } catch { /* silencioso */ }
}

async function startShare() {
  if (!state.current) { toast('Escolha um projeto primeiro.', true); return; }
  const button = $('#btnShareStart');
  button.disabled = true;
  button.textContent = 'Criando túnel…';
  try {
    const data = await api('/api/share/start', {
      method: 'POST',
      body: JSON.stringify({ path: state.current.path }),
    });
    state.share = {
      active: true,
      room_id: data.room_id,
      room_url: data.room_url,
      tunnel_url: data.tunnel_url,
      cloudflared: true,
    };
    renderShare();
    renderChatMeta();
    startRoomPolling();
    appendSystem(`Sala pública ativa: ${data.room_url}\nQuem abrir o link pode conversar e acompanhar o gate.`);
    toast('Link público criado.');
  } catch (error) {
    toast('Não consegui criar o link: ' + error.message, true);
  } finally {
    button.disabled = false;
    button.textContent = 'Criar link público';
  }
}

async function stopShare() {
  try {
    await api('/api/share/stop', { method: 'POST', body: '{}' });
    state.share = { active: false, room_id: null, room_url: null, tunnel_url: null, cloudflared: state.share.cloudflared };
    stopRoomPolling();
    renderShare();
    renderChatMeta();
    appendSystem('Link público encerrado.');
    toast('Link encerrado.');
  } catch (error) {
    toast('Não consegui encerrar: ' + error.message, true);
  }
}

function startRoomPolling() {
  if (state.roomTimer) clearInterval(state.roomTimer);
  state.roomTimer = setInterval(pollRoom, 2500);
  pollRoom();
}

function stopRoomPolling() {
  if (state.roomTimer) clearInterval(state.roomTimer);
  state.roomTimer = null;
  state.roomLastId = 0;
}

async function pollRoom() {
  if (!state.share.active || !state.share.room_id) return;
  try {
    const data = await api('/api/room/' + state.share.room_id);
    for (const message of data.messages || []) {
      const id = Number(message.id || 0);
      if (id > state.roomLastId) {
        state.roomLastId = id;
        if (message.kind === 'guest') {
          appendSystem(`${message.author} (sala): ${message.text}`);
        }
      }
    }
  } catch { /* sala pode ter sido encerrada */ }
}

/* ---------------- assistente de configuração de IA ---------------- */

const ENGINE_EMOJI = { deepseek: '🐋', openrouter: '🔀', anthropic: '🧠', cli: '⌨️' };

function renderSetupChecks(diag) {
  const checks = diag.checks || [];
  $('#setupChecks').innerHTML = checks.map((check) => `
    <div class="check-row ${check.ok ? 'ok' : 'warn'}">
      <span class="check-ico">${check.ok ? '✓' : '!'}</span>
      <div class="check-text">
        <div class="check-label">${esc(check.label)}</div>
        <div class="check-detail">${esc(check.detail)}</div>
        ${check.ok ? '' : `<div class="check-hint">${esc(check.hint)}</div>`}
      </div>
    </div>`).join('') || '<div class="empty-mini">sem verificações</div>';
}

function renderSetupEnv(diag) {
  const env = diag.env_keys || {};
  const found = Object.keys(env).filter((name) => env[name]);
  const box = $('#setupEnv');
  if (found.length) {
    box.innerHTML = `Chaves detectadas nas variáveis de ambiente: <b>${esc(found.join(', '))}</b>. Pode deixar a chave em branco para usar a do ambiente.`;
  } else {
    box.textContent = 'Nenhuma chave em variáveis de ambiente. Cole a chave do motor que quiser usar.';
  }
}

function renderSetupEngines() {
  const current = activeEngine();
  const box = $('#setupEngines');
  box.innerHTML = state.engines.map((engine) => {
    const cli = engine.kind === 'cli';
    const emoji = ENGINE_EMOJI[engine.id] || '🤖';
    const keyPlaceholder = engine.has_key ? 'chave já configurada (deixe em branco)' : 'cole a sua chave';
    return `<div class="setup-engine${current && current.id === engine.id ? ' active' : ''}" data-setup-engine="${esc(engine.id)}">
      <label class="setup-engine-head">
        <input type="radio" name="setupEngine" value="${esc(engine.id)}"${current && current.id === engine.id ? ' checked' : ''}>
        <span class="setup-engine-emoji">${emoji}</span>
        <span class="setup-engine-title">${esc(engine.label)}</span>
        <span class="badge">${cli ? 'CLI' : 'API'}</span>
        ${engine.ready ? '<span class="badge ok">pronto</span>' : ''}
      </label>
      <div class="setup-engine-fields">
        ${cli
          ? `<input class="input mono" data-setup-field="command" value="${esc(engine.command)}" placeholder='claude -p "{prompt}"' spellcheck="false">`
          : `<input class="input mono" data-setup-field="model" value="${esc(engine.model)}" placeholder="modelo" spellcheck="false">
             <input class="input mono" data-setup-field="base_url" value="${esc(engine.base_url)}" placeholder="https://..." spellcheck="false">
             <input class="input mono" type="password" data-setup-field="api_key" value="" placeholder="${esc(keyPlaceholder)}" spellcheck="false">`}
      </div>
      <div class="setup-engine-actions">
        <button class="btn ghost small" data-setup-test="${esc(engine.id)}">Testar conexão</button>
        <span class="hint" data-setup-status="${esc(engine.id)}"></span>
      </div>
    </div>`;
  }).join('');
}

function readSetupEngines() {
  const engines = [];
  $$('.setup-engine').forEach((card) => {
    const id = card.getAttribute('data-setup-engine');
    const get = (field) => {
      const input = card.querySelector(`[data-setup-field="${field}"]`);
      return input ? input.value.trim() : '';
    };
    engines.push({
      id,
      model: get('model'),
      base_url: get('base_url'),
      api_key: get('api_key'),
      command: get('command'),
    });
  });
  return engines;
}

async function testSetupEngine(id) {
  const card = document.querySelector(`.setup-engine[data-setup-engine="${id}"]`);
  const status = document.querySelector(`[data-setup-status="${id}"]`);
  if (!card || !status) return;
  status.textContent = 'testando…';
  status.className = 'hint';
  const payload = { id };
  card.querySelectorAll('[data-setup-field]').forEach((input) => {
    payload[input.getAttribute('data-setup-field')] = input.value.trim();
  });
  try {
    const result = await api('/api/engines/test', { method: 'POST', body: JSON.stringify(payload) });
    status.textContent = `${result.ok ? '✓' : '✗'} ${result.message}${result.latency_ms ? ` (${result.latency_ms} ms)` : ''}`;
    status.className = 'hint ' + (result.ok ? 'ok' : 'err');
  } catch (error) {
    status.textContent = '✗ ' + error.message;
    status.className = 'hint err';
  }
}

async function saveSetup() {
  const button = $('#btnSetupSave');
  button.disabled = true;
  button.textContent = 'Testando…';
  try {
    const engines = readSetupEngines();
    const selected = document.querySelector('input[name="setupEngine"]:checked');
    const active = selected ? selected.value : state.activeEngine;
    await api('/api/settings', {
      method: 'POST',
      body: JSON.stringify({ engines, active }),
    });
    await loadSettings();
    const engine = activeEngine();
    if (!engine) throw new Error('nenhum motor selecionado');
    const result = await api('/api/engines/test', { method: 'POST', body: JSON.stringify({ id: engine.id }) });
    const box = $('#setupResult');
    box.classList.remove('hidden');
    box.className = 'setup-result ' + (result.ok ? 'ok' : 'fail');
    box.textContent = result.ok ? `✓ ${result.message}` : `✗ ${result.message}`;
    if (result.ok) {
      toast('IA configurada. Bora construir!');
      setTimeout(() => closeModal('modalSetup'), 800);
      renderChatMeta();
      updateComposerHint();
      if (state.current) resetChat();
    }
  } catch (error) {
    const box = $('#setupResult');
    box.classList.remove('hidden');
    box.className = 'setup-result fail';
    box.textContent = '✗ ' + error.message;
  } finally {
    button.disabled = false;
    button.textContent = 'Salvar e começar';
  }
}

async function openSetup() {
  $('#setupResult').classList.add('hidden');
  $('#setupChecks').innerHTML = '<div class="empty-mini">verificando o computador…</div>';
  $('#setupEngines').innerHTML = '<div class="empty-mini">carregando…</div>';
  openModal('modalSetup');
  try {
    const diag = await api('/api/setup');
    if (diag.settings) {
      state.engines = diag.settings.engines || state.engines;
      state.activeEngine = diag.settings.active || state.activeEngine;
      renderEngineSelect();
    }
    renderSetupChecks(diag);
    renderSetupEnv(diag);
    renderSetupEngines();
  } catch (error) {
    $('#setupChecks').innerHTML = `<div class="empty-mini">Falha ao diagnosticar: ${esc(error.message)}</div>`;
  }
}

async function openSettings() {
  $('#analyticsToggle').checked = window.webuildAnalytics
    ? window.webuildAnalytics.enabled
    : false;
  await loadSettings();
  renderEngineCards();
  $('#rootPath').value = state.root;
  $('#detectResult').textContent = '—';
  openModal('modalSettings');
}

/* ---------------- GitHub ---------------- */

async function openGithub() {
  openModal('modalGithub');
  $('#githubResult').classList.add('hidden');
  await refreshGithub();
}

async function refreshGithub() {
  const status = $('#githubStatus');
  status.textContent = 'verificando…';
  try {
    const data = await api('/api/github');
    state.github = data;
    renderGithub(data);
    if (data.repo) await loadGithubPrs();
  } catch (error) {
    status.textContent = 'Falha ao consultar o GitHub: ' + error.message;
  }
}

function renderGithub(data) {
  const status = $('#githubStatus');
  const publish = $('#githubPublish');
  const repoBox = $('#githubRepoBox');
  if (!data.gh_available) {
    status.innerHTML = '<span class="badge fail">GitHub CLI ausente</span> Instale em cli.github.com e rode <code>gh auth login</code>.';
    publish.classList.add('hidden');
    repoBox.classList.add('hidden');
    return;
  }
  if (!data.gh_login) {
    status.innerHTML = '<span class="badge fail">sem login</span> Rode <code>gh auth login</code> no terminal e abra de novo.';
    publish.classList.add('hidden');
    repoBox.classList.add('hidden');
    return;
  }
  if (!state.current) {
    status.innerHTML = `<span class="badge ok">${esc(data.gh_login)}</span> escolha um projeto para publicar ou propor.`;
    publish.classList.add('hidden');
    repoBox.classList.add('hidden');
    return;
  }
  if (!data.repo) {
    status.innerHTML = `<span class="badge ok">conectado como ${esc(data.gh_login)}</span> este projeto ainda é só local.`;
    publish.classList.remove('hidden');
    repoBox.classList.add('hidden');
    if (!$('#githubRepoName').value.trim()) {
      const slug = state.current.name
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
      $('#githubRepoName').value = slug || 'meu-app';
    }
    return;
  }
  status.innerHTML = `<span class="badge ok">${esc(data.gh_login)}</span> <a href="${esc(data.repo_url)}" target="_blank" rel="noopener">${esc(data.repo)}</a> · branch <code>${esc(data.branch)}</code>`;
  publish.classList.add('hidden');
  repoBox.classList.remove('hidden');
  $('#githubRepoLink').href = data.repo_url;
  $('#githubRepoMeta').textContent = `${data.open_prs} proposta(s) aberta(s) · ${data.dirty} arquivo(s) local(is) alterado(s) · workflow ${data.workflow ? 'ativo' : 'ausente (rode publish de novo)'}`;
}

async function loadGithubPrs() {
  if (!state.current) return;
  const box = $('#githubPrs');
  try {
    const data = await api('/api/github/prs?path=' + encodeURIComponent(state.current.path));
    if (!data.ok) {
      box.innerHTML = `<div class="empty-mini">${esc(data.error || 'sem propostas')}</div>`;
      return;
    }
    const prs = data.prs || [];
    box.innerHTML = prs.length
      ? prs.map((pr) => `<a class="github-pr" href="${esc(pr.url)}" target="_blank" rel="noopener">
          <span class="github-pr-num">#${esc(pr.number)}</span>
          <span class="github-pr-title">${esc(pr.title)}</span>
          <span class="badge">${esc(pr.state || '')}${pr.mergeStateStatus ? ' · ' + esc(pr.mergeStateStatus) : ''}</span>
        </a>`).join('')
      : '<div class="empty-mini">nenhuma proposta aberta</div>';
  } catch (error) {
    box.innerHTML = `<div class="empty-mini">${esc(error.message)}</div>`;
  }
}

async function publishGithub() {
  const button = $('#btnGithubPublish');
  const label = button.textContent;
  button.disabled = true;
  button.textContent = 'Publicando…';
  const box = $('#githubResult');
  try {
    const name = $('#githubRepoName').value.trim();
    const visibility = $('#githubVisibility').value;
    const data = await api('/api/github/publish', {
      method: 'POST',
      body: JSON.stringify({ name, visibility }),
    });
    box.classList.remove('hidden');
    if (!data.ok) {
      box.className = 'setup-result fail';
      box.textContent = '✗ ' + data.error;
      return;
    }
    box.className = 'setup-result ok';
    box.innerHTML = `✓ Repositório: <a href="${esc(data.url)}" target="_blank" rel="noopener">${esc(data.url)}</a>`;
    track('publish_github');
    toast('Projeto publicado no GitHub.');
    await refreshGithub();
  } catch (error) {
    box.classList.remove('hidden');
    box.className = 'setup-result fail';
    box.textContent = '✗ ' + error.message;
  } finally {
    button.disabled = false;
    button.textContent = label;
  }
}

async function proposeGithub() {
  if (!state.current) return;
  const button = $('#btnGithubPropose');
  const label = button.textContent;
  const status = $('#githubProposeStatus');
  button.disabled = true;
  status.textContent = 'rodando gate…';
  const box = $('#githubResult');
  try {
    const title = $('#githubPrTitle').value.trim() || `Proposta: ${state.current.name}`;
    const message = $('#githubPrMessage').value.trim();
    const data = await api('/api/github/propose', {
      method: 'POST',
      body: JSON.stringify({ path: state.current.path, title, message }),
    });
    box.classList.remove('hidden');
    if (!data.ok) {
      box.className = 'setup-result fail';
      box.textContent = '✗ ' + (data.error || 'o gate não passou');
      if (data.gate) renderGate(data.gate);
      return;
    }
    box.className = 'setup-result ok';
    box.innerHTML = `✓ PR aberto: <a href="${esc(data.url)}" target="_blank" rel="noopener">${esc(data.url)}</a>${data.auto_merge ? ' · auto-merge ativo' : ''}`;
    track('propose_github', { auto_merge: !!data.auto_merge });
    toast('Proposta aberta. O gate roda no GitHub.');
    await loadGithubPrs();
  } catch (error) {
    box.classList.remove('hidden');
    box.className = 'setup-result fail';
    box.textContent = '✗ ' + error.message;
  } finally {
    button.disabled = false;
    button.textContent = label;
    status.textContent = '';
  }
}

/* ---------------- eventos ---------------- */

function bind() {
  $('#btnTeam').addEventListener('click', openTeamModal);
  $('#teamBar').addEventListener('click', (event) => {
    if (event.target.closest('#btnTeamMore')) { openTeamModal(); return; }
    const chip = event.target.closest('[data-specialist]');
    if (chip) selectSpecialist(chip.getAttribute('data-specialist'));
  });
  $('#teamCards').addEventListener('click', (event) => {
    const card = event.target.closest('[data-team-select]');
    if (card) selectSpecialist(card.getAttribute('data-team-select'));
  });
  $('#btnSaveTeam').addEventListener('click', saveTeamPrefs);

  $$('.rail-btn[data-panel]').forEach((button) => {
    button.addEventListener('click', () => openFlyout(button.getAttribute('data-panel')));
  });
  $('#btnFlyoutClose').addEventListener('click', closeFlyout);
  $('#teamFlyout').addEventListener('click', (event) => {
    const item = event.target.closest('[data-flyout-specialist]');
    if (item) selectSpecialist(item.getAttribute('data-flyout-specialist'));
  });
  $('#btnSetup').addEventListener('click', openSetup);
  $('#btnSetupTop').addEventListener('click', openSetup);
  $('#btnGithub').addEventListener('click', openGithub);
  $('#btnGithubPublish').addEventListener('click', publishGithub);
  $('#btnGithubPropose').addEventListener('click', proposeGithub);

  const analyticsToggle = $('#analyticsToggle');
  if (analyticsToggle) {
    analyticsToggle.addEventListener('change', () => {
      if (analyticsToggle.checked) {
        window.webuildAnalytics?.accept();
      } else {
        window.webuildAnalytics?.reject();
      }
      $('#consentBanner')?.classList.add('hidden');
      toast(TR('Preferência de analytics salva.'), false);
    });
  }

  const langSelect = $('#langSelect');
  if (langSelect) {
    langSelect.value = uiLang();
    langSelect.addEventListener('change', async () => {
      const value = langSelect.value;
      localStorage.setItem('webuild.lang', value);
      try {
        await api('/api/settings', {
          method: 'POST',
          body: JSON.stringify({ language: value }),
        });
      } catch { /* configuração local é opcional */ }
      window.location.reload();
    });
  }
  $('#btnSettingsRail').addEventListener('click', openSettings);
  $('#btnOpenSetup').addEventListener('click', () => { closeModal('modalSettings'); openSetup(); });
  $('#btnSetupSave').addEventListener('click', saveSetup);
  $('#setupEngines').addEventListener('click', (event) => {
    const test = event.target.closest('[data-setup-test]');
    if (test) testSetupEngine(test.getAttribute('data-setup-test'));
  });
  $('#setupEngines').addEventListener('change', (event) => {
    if (event.target.name !== 'setupEngine') return;
    $$('.setup-engine').forEach((card) => {
      card.classList.toggle('active', card.getAttribute('data-setup-engine') === event.target.value);
    });
  });

  $('#btnNew').addEventListener('click', () => {
    $('#newName').value = '';
    $('#newSummary').value = '';
    openModal('modalNew');
    setTimeout(() => $('#newName').focus(), 30);
  });

  $('#btnCreate').addEventListener('click', async () => {
    const name = $('#newName').value.trim() || 'meu-app';
    const summary = $('#newSummary').value.trim() || 'Um app criado com webuild.';
    const button = $('#btnCreate');
    button.disabled = true;
    try {
      const data = await api('/api/projects', { method: 'POST', body: JSON.stringify({ name, summary }) });
      closeModal('modalNew');
      toast('Projeto criado: ' + name);
      track('project_created');
      await loadProjects();
      if (data.git_warning) toast('Aviso de git: ' + short(data.git_warning, 90), true);
    } catch (error) {
      toast('Não consegui criar: ' + error.message, true);
    } finally {
      button.disabled = false;
    }
  });

  $('#btnGate').addEventListener('click', () => runGate(false));
  $('#btnSend').addEventListener('click', sendMessage);
  $('#input').addEventListener('keydown', (event) => {
    if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') { event.preventDefault(); sendMessage(); }
  });

  $('#engineSelect').addEventListener('change', (event) => setActiveEngine(event.target.value));

  $('#btnSettings').addEventListener('click', openSettings);
  $('#btnSaveSettings').addEventListener('click', saveSettings);
  $('#btnDetect').addEventListener('click', detectAgents);

  $('#btnShare').addEventListener('click', () => {
    refreshShare().then(() => openModal('modalShare'));
  });
  $('#btnShareStart').addEventListener('click', startShare);
  $('#btnShareStop').addEventListener('click', stopShare);

  $('#btnCopyPrompt').addEventListener('click', async () => {
    const text = $('#promptText').value;
    try { await navigator.clipboard.writeText(text); toast('Prompt copiado.'); }
    catch { const area = $('#promptText'); area.focus(); area.select(); document.execCommand('copy'); toast('Prompt copiado.'); }
  });

  $$('[data-close]').forEach((button) => {
    button.addEventListener('click', () => closeModal(button.getAttribute('data-close')));
  });
  $$('.modal').forEach((modal) => {
    modal.addEventListener('click', (event) => { if (event.target === modal) closeModal(modal.id); });
  });
  $$('.tab').forEach((tab) => {
    tab.addEventListener('click', () => {
      $$('.tab').forEach((t) => t.classList.remove('active'));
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
      $('#btnGate').disabled = true;
      $('#chatTitle').textContent = 'Vamos construir';
      $('#chatSub').textContent = 'Descreva o app que você quer criar.';
      renderFiles(); renderSpecs(); renderInfo(); resetChat(); renderChatMeta();
      return;
    }
    try { await selectProject(path); } catch (error) { toast('Não consegui abrir o projeto: ' + error.message, true); }
  });

  $('#projectList').addEventListener('click', async (event) => {
    const item = event.target.closest('[data-path]');
    if (!item) return;
    try { await selectProject(item.getAttribute('data-path')); }
    catch (error) { toast('Não consegui abrir o projeto: ' + error.message, true); }
  });

  $('#fileTree').addEventListener('click', (event) => {
    const item = event.target.closest('[data-file]');
    if (item) openFile(item.getAttribute('data-file'));
  });

  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') $$('.modal:not(.hidden)').forEach((modal) => closeModal(modal.id));
  });
}

/* ---------------- start ---------------- */

function setupConsent() {
  const banner = $('#consentBanner');
  if (!banner || !window.webuildAnalytics) return;
  if (window.webuildAnalytics.hasConsent()) {
    banner.classList.add('hidden');
    return;
  }
  banner.classList.remove('hidden');
  $('#btnConsentAccept')?.addEventListener('click', () => {
    window.webuildAnalytics.accept();
    banner.classList.add('hidden');
    track('app_open', { lang: uiLang(), desktop: /webuild-app/i.test(navigator.userAgent) });
    toast(TR('Preferência salva. Obrigado por ajudar o webuild!'));
  });
  $('#btnConsentReject')?.addEventListener('click', () => {
    window.webuildAnalytics.reject();
    banner.classList.add('hidden');
    toast(TR('Preferência salva. Nenhum dado de uso será enviado.'));
  });
}

async function init() {
  bind();
  setupConsent();
  try {
    const health = await api('/api/health');
    state.root = health.root;
    $('#serverInfo').textContent = 'local · v' + health.version;
    $('#serverDot').classList.add('ok');
    $('#rootPath').value = health.root;
    await loadTeam();
    await loadSettings();
    closeFlyout();
    resetChat();
    await refreshShare();
    await loadProjects();
    if (!state.engines.some((engine) => engine.ready)) openSetup();
    track('app_open', { lang: uiLang(), desktop: /webuild-app/i.test(navigator.userAgent) });
  } catch (error) {
    $('#serverInfo').textContent = 'servidor offline';
    toast('Falha ao falar com o servidor: ' + error.message, true);
  }
}

init();
