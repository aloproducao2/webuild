/* webuild — Google Analytics 4 (opcional e desativável).
 *
 * Envia apenas eventos de uso anônimos (abertura do app, gate, projeto, publicação).
 * Nenhum conteúdo de projeto, chave ou mensagem é enviado. Para desativar:
 * Configurações → "Compartilhar dados de uso" ou localStorage['webuild.analytics'] = '0'.
 */
(function () {
  const GA_ID = 'G-6B798YQVS1';
  const enabled = localStorage.getItem('webuild.analytics') !== '0';

  window.webuildTrack = function (name, params) {
    if (!enabled || typeof window.gtag !== 'function') return;
    try {
      window.gtag('event', name, params || {});
    } catch { /* analytics nunca deve quebrar o app */ }
  };

  if (!enabled) return;

  window.dataLayer = window.dataLayer || [];
  window.gtag = function () {
    window.dataLayer.push(arguments);
  };
  window.gtag('js', new Date());
  window.gtag('config', GA_ID, { anonymize_ip: true });

  const script = document.createElement('script');
  script.async = true;
  script.src = 'https://www.googletagmanager.com/gtag/js?id=' + GA_ID;
  document.head.appendChild(script);
})();
