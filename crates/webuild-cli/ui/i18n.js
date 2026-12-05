/* webuild — i18n leve (pt-BR, English, Español).
 *
 * Traduz a interface por correspondência exata de textos e atributos. Conteúdo
 * do usuário/IA não é traduzido. A troca de idioma salva a preferência e recarrega.
 */
(function () {
  const SUPPORTED = ['pt-BR', 'en', 'es'];
  const saved = localStorage.getItem('webuild.lang');
  const nav = (navigator.language || 'pt-BR').toLowerCase();
  const detected = nav.startsWith('en') ? 'en' : nav.startsWith('es') ? 'es' : 'pt-BR';
  const lang = SUPPORTED.includes(saved) ? saved : detected;
  window.WEBUILD_LANG = lang;
  window.WEBUILD_I18N = true;

  const en = {
    // topo / navegação
    'webuild — estúdio de apps': 'webuild — app studio',
    'estúdio de apps': 'app studio',
    'Projeto atual': 'Current project',
    '— sem projeto —': '— no project —',
    'Compartilhar': 'Share',
    '+ Novo app': '+ New app',
    'Rodar gate': 'Run gate',
    'Assistente de IA': 'AI assistant',
    'Motores e configurações': 'Engines and settings',
    'GitHub: publicar e propostas': 'GitHub: publish and proposals',
    'Projetos': 'Projects',
    'Arquivos do projeto': 'Project files',
    'Especificações': 'Specs',
    'Equipe de especialistas': 'Specialists',
    'Fechar': 'Close',
    'Seus apps': 'Your apps',
    'carregando…': 'loading…',
    '(avançado)': '(advanced)',
    'selecione um projeto': 'select a project',
    'Equipe': 'Team',
    'Personalizar equipe': 'Customize team',
    'conectando…': 'connecting…',
    // chat
    'Vamos construir': "Let's build",
    'Descreva o app que você quer criar.': 'Describe the app you want to build.',
    'Quem vai trabalhar nesta tarefa?': 'Who works on this task?',
    'Ex.: quero um app que organiza minhas ideias de vídeo em um quadro com colunas...':
      'E.g. an app that organizes my video ideas in a board with columns…',
    'modo manual — sem agente conectado': 'manual mode — no agent connected',
    'Enviar': 'Send',
    'Projeto': 'Project',
    'Nenhum gate rodado ainda.': 'No gate run yet.',
    'modo manual': 'manual mode',
    'personalizar': 'customize',
    'sala pública ativa': 'public room active',
    // GitHub
    'Publique o projeto para colaboração durável: PR = proposta, check obrigatório do gate e auto-merge quando passa.':
      'Publish the project for durable collaboration: PR = proposal, required gate check and auto-merge when it passes.',
    'verificando…': 'checking…',
    'Publicar projeto': 'Publish project',
    'Nome do repositório': 'Repository name',
    'Visibilidade': 'Visibility',
    'Público': 'Public',
    'Privado': 'Private',
    'Publicar': 'Publish',
    'Cria o repositório, envia o código e configura o check obrigatório gate.':
      'Creates the repository, pushes the code and configures the required gate check.',
    'Abrir repositório': 'Open repository',
    'Propor mudanças': 'Propose changes',
    'Título': 'Title',
    'Resumo': 'Summary',
    'O que muda e por quê. O diff e o relatório do gate entram sozinhos.':
      'What changes and why. The diff and gate report are added automatically.',
    'Rodar gate e propor': 'Run gate and propose',
    'Propostas abertas': 'Open proposals',
    '—': '—',
    // equipe
    'Equipe de especialistas': 'Specialist team',
    'Cada especialista tem um jeito e uma área. O Maestro coordena e delega para quem entende do assunto — você escolhe com quem falar.':
      'Each specialist has a style and an area. The Maestro coordinates and delegates to the right expert — you choose who to talk to.',
    'Como te chamamos?': 'What should we call you?',
    'Seu nome ou apelido': 'Your name or nickname',
    'Tom divertido': 'Playful tone',
    '(personalidade e emojis)': '(personality and emojis)',
    'Salvar preferências': 'Save preferences',
    // novo app
    'Novo app': 'New app',
    'Escolha um nome e descreva o problema. O webuild cria a estrutura, a spec e os testes.':
      'Pick a name and describe the problem. webuild creates the structure, spec and tests.',
    'Nome do app': 'App name',
    'O que ele resolve?': 'What does it solve?',
    'Ex.: organizar minhas ideias de vídeos em um quadro simples.':
      'E.g. organize my video ideas in a simple board.',
    'Cancelar': 'Cancel',
    'Criar app': 'Create app',
    // configurações
    'Motores de IA': 'AI engines',
    'Configure os motores por API (DeepSeek, OpenRouter, Claude) ou o agente CLI local. As chaves ficam só neste computador e nunca são enviadas a terceiros além do próprio motor.':
      'Configure API engines (DeepSeek, OpenRouter, Claude) or a local CLI agent. Keys stay on this computer and are only sent to the chosen provider.',
    '✨ Configurar com assistente': '✨ Set up with assistant',
    'Motor ativo': 'Active engine',
    'Diagnóstico e pasta de projetos': 'Diagnostics and projects folder',
    'Detectar agentes CLI': 'Detect CLI agents',
    'Raiz de projetos': 'Projects root',
    'Salvar motores': 'Save engines',
    // assistente
    '✨ Configurar sua IA': '✨ Set up your AI',
    'Eu verifico o que já existe neste computador, uso chaves que você já tenha no ambiente e testo a conexão antes de começar.':
      'I check what already exists on this computer, reuse keys from your environment and test the connection before starting.',
    '1. Este computador': '1. This computer',
    '2. Escolha sua IA': '2. Choose your AI',
    'Depois': 'Later',
    'Salvar e começar': 'Save and start',
    'Testar conexão': 'Test connection',
    'conectado': 'connected',
    'pronto': 'ready',
    'sem chave': 'no key',
    'cole a sua chave': 'paste your key',
    // compartilhar
    'Compartilhar e colaborar': 'Share and collaborate',
    'Cria uma sala pública temporária usando um túnel Cloudflare. Só a sala e o hub ficam visíveis: configurações, chaves, arquivos e gate continuam bloqueados para visitantes.':
      'Creates a temporary public room through a Cloudflare tunnel. Only the room and hub are visible; settings, keys, files and gates stay blocked for visitors.',
    'Criar link público': 'Create public link',
    'Encerrar link': 'End link',
    // prompt / arquivo
    'Prompt para a sua IA': 'Prompt for your AI',
    'Cole este prompt no seu agente (DeepSeek Harness, Claude Code, Codex...) com a pasta do projeto aberta. Depois volte e rode o gate.':
      'Paste this prompt into your agent (DeepSeek Harness, Claude Code, Codex…) with the project folder open. Then come back and run the gate.',
    'Copiar prompt': 'Copy prompt',
    'arquivo': 'file',
    // estados e mensagens
    'Nenhum projeto ainda.': 'No projects yet.',
    'Nenhum arquivo.': 'No files.',
    'Nenhuma especificação.': 'No specs.',
    'Selecione um projeto na lista.': 'Select a project from the list.',
    'Selecione um projeto para ver os detalhes.': 'Select a project to see details.',
    'Rodando...': 'Running…',
    'rodando…': 'running…',
    'Salvando...': 'Saving…',
    'Criando...': 'Creating…',
    'copiado!': 'copied!',
    'Copiar': 'Copy',
    'Voltar': 'Back',
    'Erro': 'Error',
    'aviso': 'warning',
    'sim': 'yes',
    'não': 'no',
    // equipe (nomes/papéis)
    'Maestro': 'Maestro',
    'Construtor': 'Builder',
    'Testador': 'Tester',
    'Crítico': 'Critic',
    'Arquiteto': 'Architect',
    'Designer': 'Designer',
    'Streamer': 'Streamer',
    'Narrador': 'Narrator',
    'Guardião': 'Guardian',
    'coordenação': 'coordination',
    'implementação': 'implementation',
    'testes e TDD': 'tests and TDD',
    'revisão': 'review',
    'arquitetura e spec': 'architecture and spec',
    'interface e experiência': 'interface and experience',
    'áudio, vídeo e live': 'audio, video and live',
    'documentação e skills': 'documentation and skills',
    'segurança e licenças': 'security and licensing',
    'construção': 'building',
    'assumiu': 'is on it',
    'no comando': 'in charge',
    'equipe': 'team',
    'configure sua IA ✨': 'set up your AI ✨',
    'configurar': 'configure',
    'personalizar': 'customize',
    'Bora montar o time? Eu chamo os especialistas certos.':
      "Let's assemble the team? I'll call the right specialists.",
    'Menos código, mais funcionando.': 'Less code, more working.',
    'Se não falha antes, não vale.': 'If it does not fail first, it does not count.',
    'Eu não vi a conversa. Prove.': "I wasn't in the conversation. Prove it.",
    'A menor estrutura que resolve.': 'The smallest structure that works.',
    'Se a pessoa precisa de manual, o design falhou.': 'If it needs a manual, the design failed.',
    'Latência baixa, convidado feliz.': 'Low latency, happy guest.',
    'Se ninguém entende, não está pronto.': 'If nobody understands it, it is not ready.',
    'Chave no código? Nem pensar.': 'Key in the code? No way.',
    'E aí{nick}!': 'Hey{nick}!',
    'Olá{nick}.': 'Hi{nick}.',
    'Aqui é o {emoji} {name}, especialista em {area}. {tagline}':
      'This is {emoji} {name}, specialist in {area}. {tagline}',
    '{name} na área.': '{name} on duty.',
    'O que vamos construir em {project}?': 'What are we building in {project}?',
    'Crie um projeto novo ou escolha um na lista. A IA escreve código com testes; o gate decide o que está pronto.':
      'Create a new project or pick one from the list. AI writes code with tests; the gate decides what is ready.',
    'Descreva uma mudança, um bug ou uma ideia: o motor propõe teste e código, e o gate confere.':
      'Describe a change, a bug or an idea: the engine proposes a test and code, and the gate checks it.',
    'App de tarefas': 'Task app',
    'Estúdio de live': 'Live studio',
    'Cortes de vídeo': 'Video clips',
    'Nova funcionalidade': 'New feature',
    'Próximo passo': 'Next step',
    'Explicar o projeto': 'Explain the project',
    'PRONTO — passou no gate': 'READY — gate passed',
    'AINDA NÃO — corrija o que falhou': 'NOT YET — fix what failed',
    '{ok}/{total} portas ok': '{ok}/{total} gates ok',
    'ver saída': 'show output',
    'Rodando gate…': 'Running gate…',
    'testes, spec e prova do vermelho': 'tests, spec and red-proof',
    'Erro no gate': 'Gate error',
    'Gate passou: pronto para propor.': 'Gate passed: ready to propose.',
    'Gate ainda não passou — veja os detalhes.': 'Gate has not passed yet — check the details.',
    'Compartilhar dados de uso anônimos (Google Analytics)':
      'Share anonymous usage data (Google Analytics)',
    'Antes de começar, uma escolha de privacidade':
      'Before we start, a privacy choice',
    'Podemos enviar dados de uso anônimos (Google Analytics) para melhorar o webuild. Nada de projetos, arquivos, prompts ou chaves — só eventos de uso.':
      'We can send anonymous usage data (Google Analytics) to improve webuild. No projects, files, prompts or keys — only usage events.',
    'Saiba mais': 'Learn more',
    'Recusar': 'Decline',
    'Aceitar analytics': 'Accept analytics',
    'Preferência salva. Obrigado por ajudar o webuild!':
      'Preference saved. Thanks for helping webuild!',
    'Preferência salva. Nenhum dado de uso será enviado.':
      'Preference saved. No usage data will be sent.',
    'Preferência de analytics salva.': 'Analytics preference saved.',
  };

  const es = {
    'webuild — estúdio de apps': 'webuild — estudio de apps',
    'estúdio de apps': 'estudio de apps',
    'Projeto atual': 'Proyecto actual',
    '— sem projeto —': '— sin proyecto —',
    'Compartilhar': 'Compartir',
    '+ Novo app': '+ Nueva app',
    'Rodar gate': 'Ejecutar gate',
    'Assistente de IA': 'Asistente de IA',
    'Motores e configurações': 'Motores y configuración',
    'GitHub: publicar e propostas': 'GitHub: publicar y propuestas',
    'Projetos': 'Proyectos',
    'Arquivos do projeto': 'Archivos del proyecto',
    'Especificações': 'Especificaciones',
    'Equipe de especialistas': 'Especialistas',
    'Fechar': 'Cerrar',
    'Seus apps': 'Tus apps',
    'carregando…': 'cargando…',
    '(avançado)': '(avanzado)',
    'selecione um projeto': 'selecciona un proyecto',
    'Equipe': 'Equipo',
    'Personalizar equipe': 'Personalizar equipo',
    'conectando…': 'conectando…',
    'Vamos construir': 'Vamos a construir',
    'Descreva o app que você quer criar.': 'Describe la app que quieres crear.',
    'Quem vai trabalhar nesta tarefa?': '¿Quién trabajará en esta tarea?',
    'Ex.: quero um app que organiza minhas ideias de vídeo em um quadro com colunas...':
      'Ej.: una app que organiza mis ideas de video en un tablero con columnas…',
    'modo manual — sem agente conectado': 'modo manual — sin agente conectado',
    'Enviar': 'Enviar',
    'Projeto': 'Proyecto',
    'Nenhum gate rodado ainda.': 'Aún no se ejecutó el gate.',
    'modo manual': 'modo manual',
    'personalizar': 'personalizar',
    'sala pública ativa': 'sala pública activa',
    'Publique o projeto para colaboração durável: PR = proposta, check obrigatório do gate e auto-merge quando passa.':
      'Publica el proyecto para colaboración duradera: PR = propuesta, check obligatorio del gate y auto-merge cuando pasa.',
    'verificando…': 'verificando…',
    'Publicar projeto': 'Publicar proyecto',
    'Nome do repositório': 'Nombre del repositorio',
    'Visibilidade': 'Visibilidad',
    'Público': 'Público',
    'Privado': 'Privado',
    'Publicar': 'Publicar',
    'Cria o repositório, envia o código e configura o check obrigatório gate.':
      'Crea el repositorio, envía el código y configura el check obligatorio gate.',
    'Abrir repositório': 'Abrir repositorio',
    'Propor mudanças': 'Proponer cambios',
    'Título': 'Título',
    'Resumo': 'Resumen',
    'O que muda e por quê. O diff e o relatório do gate entram sozinhos.':
      'Qué cambia y por qué. El diff y el informe del gate se añaden solos.',
    'Rodar gate e propor': 'Ejecutar gate y proponer',
    'Propostas abertas': 'Propuestas abiertas',
    'Equipe de especialistas': 'Equipo de especialistas',
    'Cada especialista tem um jeito e uma área. O Maestro coordena e delega para quem entende do assunto — você escolhe com quem falar.':
      'Cada especialista tiene un estilo y un área. El Maestro coordina y delega en quien entiende del tema — tú eliges con quién hablar.',
    'Como te chamamos?': '¿Cómo te llamamos?',
    'Seu nome ou apelido': 'Tu nombre o apodo',
    'Tom divertido': 'Tono divertido',
    '(personalidade e emojis)': '(personalidad y emojis)',
    'Salvar preferências': 'Guardar preferencias',
    'Novo app': 'Nueva app',
    'Escolha um nome e descreva o problema. O webuild cria a estrutura, a spec e os testes.':
      'Elige un nombre y describe el problema. webuild crea la estructura, la spec y las pruebas.',
    'Nome do app': 'Nombre de la app',
    'O que ele resolve?': '¿Qué problema resuelve?',
    'Ex.: organizar minhas ideias de vídeos em um quadro simples.':
      'Ej.: organizar mis ideas de video en un tablero simple.',
    'Cancelar': 'Cancelar',
    'Criar app': 'Crear app',
    'Motores de IA': 'Motores de IA',
    'Configure os motores por API (DeepSeek, OpenRouter, Claude) ou o agente CLI local. As chaves ficam só neste computador e nunca são enviadas a terceiros além do próprio motor.':
      'Configura motores por API (DeepSeek, OpenRouter, Claude) o un agente CLI local. Las claves quedan en este equipo y solo se envían al proveedor elegido.',
    '✨ Configurar com assistente': '✨ Configurar con asistente',
    'Motor ativo': 'Motor activo',
    'Diagnóstico e pasta de projetos': 'Diagnóstico y carpeta de proyectos',
    'Detectar agentes CLI': 'Detectar agentes CLI',
    'Raiz de projetos': 'Raíz de proyectos',
    'Salvar motores': 'Guardar motores',
    '✨ Configurar sua IA': '✨ Configura tu IA',
    'Eu verifico o que já existe neste computador, uso chaves que você já tenha no ambiente e testo a conexão antes de começar.':
      'Reviso lo que ya existe en este equipo, uso claves de tu entorno y pruebo la conexión antes de empezar.',
    '1. Este computador': '1. Este equipo',
    '2. Escolha sua IA': '2. Elige tu IA',
    'Depois': 'Después',
    'Salvar e começar': 'Guardar y empezar',
    'Testar conexão': 'Probar conexión',
    'conectado': 'conectado',
    'pronto': 'listo',
    'sem chave': 'sin clave',
    'cole a sua chave': 'pega tu clave',
    'Compartilhar e colaborar': 'Compartir y colaborar',
    'Cria uma sala pública temporária usando um túnel Cloudflare. Só a sala e o hub ficam visíveis: configurações, chaves, arquivos e gate continuam bloqueados para visitantes.':
      'Crea una sala pública temporal con un túnel Cloudflare. Solo la sala y el hub son visibles; configuración, claves, archivos y gate siguen bloqueados para visitantes.',
    'Criar link público': 'Crear enlace público',
    'Encerrar link': 'Cerrar enlace',
    'Prompt para a sua IA': 'Prompt para tu IA',
    'Cole este prompt no seu agente (DeepSeek Harness, Claude Code, Codex...) com a pasta do projeto aberta. Depois volte e rode o gate.':
      'Pega este prompt en tu agente (DeepSeek Harness, Claude Code, Codex…) con la carpeta del proyecto abierta. Luego vuelve y ejecuta el gate.',
    'Copiar prompt': 'Copiar prompt',
    'arquivo': 'archivo',
    'Nenhum projeto ainda.': 'Aún no hay proyectos.',
    'Nenhum arquivo.': 'Sin archivos.',
    'Nenhuma especificação.': 'Sin especificaciones.',
    'Selecione um projeto na lista.': 'Selecciona un proyecto de la lista.',
    'Selecione um projeto para ver os detalhes.': 'Selecciona un proyecto para ver los detalles.',
    'Rodando...': 'Ejecutando…',
    'rodando…': 'ejecutando…',
    'Salvando...': 'Guardando…',
    'Criando...': 'Creando…',
    'copiado!': '¡copiado!',
    'Copiar': 'Copiar',
    'Voltar': 'Volver',
    'Erro': 'Error',
    'aviso': 'aviso',
    'sim': 'sí',
    'não': 'no',
    'Maestro': 'Maestro',
    'Construtor': 'Constructor',
    'Testador': 'Tester',
    'Crítico': 'Crítico',
    'Arquiteto': 'Arquitecto',
    'Designer': 'Diseñador',
    'Streamer': 'Streamer',
    'Narrador': 'Narrador',
    'Guardião': 'Guardián',
    'coordenação': 'coordinación',
    'implementação': 'implementación',
    'testes e TDD': 'pruebas y TDD',
    'revisão': 'revisión',
    'arquitetura e spec': 'arquitectura y spec',
    'interface e experiência': 'interfaz y experiencia',
    'áudio, vídeo e live': 'audio, video y directo',
    'documentação e skills': 'documentación y skills',
    'segurança e licenças': 'seguridad y licencias',
    'construção': 'construcción',
    'assumiu': 'está en ello',
    'no comando': 'al mando',
    'equipe': 'equipo',
    'configure sua IA ✨': 'configura tu IA ✨',
    'configurar': 'configurar',
    'personalizar': 'personalizar',
    'Bora montar o time? Eu chamo os especialistas certos.':
      '¿Armamos el equipo? Yo llamo a los especialistas correctos.',
    'Menos código, mais funcionando.': 'Menos código, más funcionando.',
    'Se não falha antes, não vale.': 'Si no falla antes, no vale.',
    'Eu não vi a conversa. Prove.': 'Yo no vi la conversación. Demuéstralo.',
    'A menor estrutura que resolve.': 'La estructura más pequeña que resuelve.',
    'Se a pessoa precisa de manual, o design falhou.': 'Si necesita manual, el diseño falló.',
    'Latência baixa, convidado feliz.': 'Baja latencia, invitado feliz.',
    'Se ninguém entende, não está pronto.': 'Si nadie entiende, no está listo.',
    'Chave no código? Nem pensar.': '¿Clave en el código? Ni hablar.',
    'E aí{nick}!': '¡Hey{nick}!',
    'Olá{nick}.': 'Hola{nick}.',
    'Aqui é o {emoji} {name}, especialista em {area}. {tagline}':
      'Aquí está {emoji} {name}, especialista en {area}. {tagline}',
    '{name} na área.': '{name} en acción.',
    'O que vamos construir em {project}?': '¿Qué vamos a construir en {project}?',
    'Crie um projeto novo ou escolha um na lista. A IA escreve código com testes; o gate decide o que está pronto.':
      'Crea un proyecto nuevo o elige uno de la lista. La IA escribe código con pruebas; el gate decide qué está listo.',
    'Descreva uma mudança, um bug ou uma ideia: o motor propõe teste e código, e o gate confere.':
      'Describe un cambio, un bug o una idea: el motor propone prueba y código, y el gate lo verifica.',
    'App de tarefas': 'App de tareas',
    'Estúdio de live': 'Estudio de directo',
    'Cortes de vídeo': 'Clips de video',
    'Nova funcionalidade': 'Nueva funcionalidad',
    'Próximo passo': 'Siguiente paso',
    'Explicar o projeto': 'Explicar el proyecto',
    'PRONTO — passou no gate': 'LISTO — aprobó el gate',
    'AINDA NÃO — corrija o que falhou': 'AÚN NO — corrige lo que falló',
    '{ok}/{total} portas ok': '{ok}/{total} puertas ok',
    'ver saída': 'ver salida',
    'Rodando gate…': 'Ejecutando gate…',
    'testes, spec e prova do vermelho': 'pruebas, spec y prueba del rojo',
    'Erro no gate': 'Error en el gate',
    'Gate passou: pronto para propor.': 'Gate aprobado: listo para proponer.',
    'Gate ainda não passou — veja os detalhes.': 'El gate aún no pasó — mira los detalles.',
    'Compartilhar dados de uso anônimos (Google Analytics)':
      'Compartir datos de uso anónimos (Google Analytics)',
    'Antes de começar, uma escolha de privacidade':
      'Antes de empezar, una elección de privacidad',
    'Podemos enviar dados de uso anônimos (Google Analytics) para melhorar o webuild. Nada de projetos, arquivos, prompts ou chaves — só eventos de uso.':
      'Podemos enviar datos de uso anónimos (Google Analytics) para mejorar webuild. Nada de proyectos, archivos, prompts o claves — solo eventos de uso.',
    'Saiba mais': 'Saber más',
    'Recusar': 'Rechazar',
    'Aceitar analytics': 'Aceptar analytics',
    'Preferência salva. Obrigado por ajudar o webuild!':
      '¡Preferencia guardada. Gracias por ayudar a webuild!',
    'Preferência salva. Nenhum dado de uso será enviado.':
      'Preferencia guardada. No se enviarán datos de uso.',
    'Preferência de analytics salva.': 'Preferencia de analytics guardada.',
  };

  const dict = { en, es }[lang] || {};
  window.TR = (text) => dict[text] || text;
  window.TRV = (text, vars) => {
    let out = dict[text] || text;
    Object.keys(vars || {}).forEach((key) => {
      out = out.split('{' + key + '}').join(vars[key]);
    });
    return out;
  };

  const SKIP = new Set(['SCRIPT', 'STYLE', 'PRE', 'CODE', 'TEXTAREA']);
  const originalAttrs = new WeakMap();

  function translateAttrs(el) {
    ['placeholder', 'title', 'aria-label'].forEach((attr) => {
      if (!el.hasAttribute || !el.hasAttribute(attr)) return;
      let stored = originalAttrs.get(el);
      if (!stored) { stored = {}; originalAttrs.set(el, stored); }
      if (!(attr in stored)) stored[attr] = el.getAttribute(attr);
      const value = stored[attr];
      const translated = dict[value.trim()];
      if (translated) {
        el.setAttribute(attr, value.replace(value.trim(), translated));
      }
    });
  }

  function translateNode(node) {
    if (node.nodeType === Node.TEXT_NODE) {
      const text = node.nodeValue;
      const trimmed = text.trim();
      if (!trimmed) return;
      const translated = dict[trimmed];
      if (translated && translated !== trimmed) {
        node.nodeValue = text.replace(trimmed, translated);
      }
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return;
    translateAttrs(node);
    if (SKIP.has(node.tagName)) return;
    node.childNodes.forEach(translateNode);
  }

  function translateTitle() {
    if (dict[document.title]) document.title = dict[document.title];
  }

  function apply() {
    document.documentElement.lang = lang;
    translateTitle();
    translateNode(document.body);
  }

  window.webuildApplyI18n = apply;

  document.addEventListener('DOMContentLoaded', () => {
    apply();
    const observer = new MutationObserver((mutations) => {
      mutations.forEach((mutation) => {
        if (mutation.type === 'characterData') {
          translateNode(mutation.target);
        }
        mutation.addedNodes.forEach((node) => translateNode(node));
      });
    });
    observer.observe(document.body, { childList: true, subtree: true, characterData: true });
    document.dispatchEvent(new CustomEvent('webuild:i18n-ready', { detail: { lang } }));
  });
})();
