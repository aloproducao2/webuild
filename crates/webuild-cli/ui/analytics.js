/* webuild — Google Analytics 4 com consentimento (LGPD/GDPR).
 *
 * Nenhum dado é enviado antes do usuário aceitar. A escolha fica em
 * localStorage['webuild.analytics.consent'] = '1' (aceitou) / '0' (recusou)
 * e pode ser mudada em Configurações.
 */
(function () {
  const GA_ID = 'G-6B798YQVS1';
  const CONSENT_KEY = 'webuild.analytics.consent';
  const PREF_KEY = 'webuild.analytics';
  let loaded = false;

  function hasConsent() {
    return localStorage.getItem(CONSENT_KEY) === '1';
  }

  function preferenceEnabled() {
    return localStorage.getItem(PREF_KEY) !== '0';
  }

  function enabled() {
    return hasConsent() && preferenceEnabled();
  }

  function load() {
    if (loaded || !enabled()) return;
    loaded = true;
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
  }

  window.webuildTrack = function (name, params) {
    if (!enabled() || typeof window.gtag !== 'function') return;
    try {
      window.gtag('event', name, params || {});
    } catch { /* analytics nunca deve quebrar o app */ }
  };

  window.webuildAnalytics = {
    get enabled() { return enabled(); },
    hasConsent,
    load,
    accept() {
      localStorage.setItem(CONSENT_KEY, '1');
      localStorage.setItem(PREF_KEY, '1');
      load();
    },
    reject() {
      localStorage.setItem(CONSENT_KEY, '1');
      localStorage.setItem(PREF_KEY, '0');
    },
  };

  // Usuários que já aceitaram em uma sessão anterior carregam direto.
  if (enabled()) load();
})();
