class Dom {
  static blockedAttrs = /^(on.*|style|title)$/i;
  static urlAttrs = /^(href|src|action|formaction)$/i;
  static safeUrl = /^(https?:|mailto:|tel:|\/|\.\/|\.\.\/|#|\?|[^:]*$)/i;
  static fieldDefaults = { autocomplete: 'off', autocorrect: 'off', autocapitalize: 'off' };
  static mediaDefaults = { playsinline: true, disablepictureinpicture: true, disableremoteplayback: true, controlslist: 'nodownload nofullscreen noremoteplayback' };
  static defaults = { input: Dom.fieldDefaults, textarea: Dom.fieldDefaults, form: { novalidate: true, autocomplete: 'off' }, video: Dom.mediaDefaults, audio: Dom.mediaDefaults };

  static el(tag, attrs = {}, children = []) {
    const node = document.createElement(tag);
    const merged = { ...(Dom.defaults[String(tag).toLowerCase()] || {}), ...attrs };
    for (const [key, value] of Object.entries(merged)) {
      if (value === null || value === undefined || value === false) continue;
      if (key === 'text') node.textContent = String(value);
      else if (key === 'dataset') Object.assign(node.dataset, value);
      else if (key === 'class') node.className = value;
      else if (Dom.blockedAttrs.test(key)) continue;
      else if (Dom.urlAttrs.test(key) && !Dom.safeUrl.test(String(value).trim())) continue;
      else node.setAttribute(key, value === true ? '' : String(value));
    }
    for (const child of [].concat(children)) {
      if (child === null || child === undefined) continue;
      node.append(typeof child === 'string' ? document.createTextNode(child) : child);
    }
    return node;
  }

  static clear(node) {
    while (node.firstChild) node.removeChild(node.firstChild);
    return node;
  }

  static closest(event, selector = '[data-action]') {
    return event.target instanceof Element ? event.target.closest(selector) : null;
  }
}

class Tokens {
  static cache = new Map();

  static get(name) {
    if (Tokens.cache.has(name)) return Tokens.cache.get(name);
    const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
    if (value) Tokens.cache.set(name, value);
    return value;
  }

  static ms(name) {
    const raw = Tokens.get(name);
    if (raw.endsWith('ms')) return parseFloat(raw) || 0;
    if (raw.endsWith('s')) return (parseFloat(raw) || 0) * 1000;
    return parseFloat(raw) || 0;
  }
}

class Media {
  static lists = new Map();

  static query(q) {
    if (!Media.lists.has(q)) Media.lists.set(q, window.matchMedia(q));
    return Media.lists.get(q);
  }

  static matches(q) {
    return Media.query(q).matches;
  }
}

class Device {
  static osNames = { ios: 'iOS', ipados: 'iPadOS', android: 'Android', tizen: 'Tizen', webos: 'webOS', macos: 'macOS', windows: 'Windows', chromeos: 'ChromeOS', linux: 'Linux', unknown: 'Unbekannt' };
  static browserNames = { safari: 'Safari', chrome: 'Chrome', edge: 'Edge', firefox: 'Firefox', samsung: 'Samsung Internet', opera: 'Opera', uc: 'UC Browser', yandex: 'Yandex', huawei: 'Huawei Browser', miui: 'Mi Browser', unknown: 'Unbekannt' };
  static engineNames = { webkit: 'WebKit', blink: 'Blink', gecko: 'Gecko', unknown: 'Unbekannt' };
  static formNames = { phone: 'Smartphone', tablet: 'Tablet', desktop: 'Desktop', tv: 'TV' };
  static tvPattern = /SMART-TV|SmartTV|Tizen|Web0S|webOS|BRAVIA|NetCast|HbbTV|AFT[A-Z]|CrKey|GoogleTV|Android ?TV|Roku|PlayStation|Xbox/i;
  static sizes = [[600, 'compact'], [840, 'medium'], [Infinity, 'expanded']];
  static browsers = [
    ['edge', /(?:Edg|EdgA|EdgiOS)\/(\d+)/],
    ['opera', /(?:OPR|OPT)\/(\d+)/],
    ['samsung', /SamsungBrowser\/(\d+)/],
    ['uc', /UCBrowser\/(\d+)/],
    ['yandex', /YaBrowser\/(\d+)/],
    ['huawei', /HuaweiBrowser\/(\d+)/],
    ['miui', /MiuiBrowser\/(\d+)/],
    ['firefox', /(?:Firefox|FxiOS)\/(\d+)/],
    ['chrome', /(?:Chrome|CriOS)\/(\d+)/],
    ['safari', /Version\/(\d+)[^]*Safari\//]
  ];
  static inAppPattern = /FBAN|FBAV|Instagram|Line\/|MicroMessenger|TikTok|Snapchat|; wv\)/;
  static watched = ['(pointer: coarse)', '(hover: hover)', '(display-mode: standalone)', '(prefers-reduced-motion: reduce)'];
  static listeners = new Set();
  static current = null;
  static frame = 0;

  static get ua() {
    return navigator.userAgent || '';
  }

  static get touchPoints() {
    return navigator.maxTouchPoints || 0;
  }

  static get info() {
    if (!Device.current) Device.current = Device.detect();
    return Device.current;
  }

  static os(ua, touchPoints) {
    if (/iPad/.test(ua) || (/Macintosh/.test(ua) && touchPoints > 1 && !navigator.userAgentData)) return 'ipados';
    if (/iPhone|iPod/.test(ua)) return 'ios';
    if (/Tizen/.test(ua)) return 'tizen';
    if (/Web0S|webOS/.test(ua)) return 'webos';
    if (/Android/.test(ua)) return 'android';
    if (/CrOS/.test(ua)) return 'chromeos';
    if (/Windows/.test(ua)) return 'windows';
    if (/Macintosh|Mac OS X/.test(ua)) return 'macos';
    if (/Linux/.test(ua)) return 'linux';
    return 'unknown';
  }

  static browser(ua) {
    for (const [name, pattern] of Device.browsers) {
      const match = ua.match(pattern);
      if (match) return { name, version: parseInt(match[1], 10) || 0 };
    }
    return { name: 'unknown', version: 0 };
  }

  static engine(ua, os, browser) {
    if (os === 'ios' || os === 'ipados' || browser === 'safari') return 'webkit';
    if (browser === 'firefox') return 'gecko';
    if (/Chrome\//.test(ua)) return 'blink';
    if (/AppleWebKit/.test(ua)) return 'webkit';
    return 'unknown';
  }

  static form(ua, os) {
    if (Device.tvPattern.test(ua)) return 'tv';
    if (os === 'ios') return 'phone';
    if (os === 'ipados') return 'tablet';
    if (os === 'android') return /Mobile/.test(ua) ? 'phone' : 'tablet';
    return 'desktop';
  }

  static parse(ua, touchPoints) {
    const os = Device.os(ua, touchPoints);
    const browser = Device.browser(ua);
    const engine = Device.engine(ua, os, browser.name);
    const form = Device.form(ua, os);
    return {
      os,
      osName: Device.osNames[os],
      browser: browser.name,
      browserName: Device.browserNames[browser.name],
      version: browser.version,
      engine,
      engineName: Device.engineNames[engine],
      form,
      formName: Device.formNames[form],
      inApp: Device.inAppPattern.test(ua)
    };
  }

  static get lowPower() {
    const connection = navigator.connection;
    const memory = navigator.deviceMemory;
    const cores = navigator.hardwareConcurrency;
    return Boolean(connection && connection.saveData) || (typeof memory === 'number' && memory <= 2) || (typeof cores === 'number' && cores <= 2);
  }

  static size(width) {
    return Device.sizes.find(([limit]) => width < limit)[1];
  }

  static screen() {
    const width = Math.round(window.innerWidth || document.documentElement.clientWidth || 0);
    const height = Math.round(window.innerHeight || document.documentElement.clientHeight || 0);
    const dpr = Math.round((window.devicePixelRatio || 1) * 100) / 100;
    return {
      width,
      height,
      dpr,
      physical: `${Math.round((window.screen ? window.screen.width : width) * dpr)}×${Math.round((window.screen ? window.screen.height : height) * dpr)}`,
      orientation: width >= height ? 'landscape' : 'portrait',
      size: Device.size(width)
    };
  }

  static hardware() {
    const connection = navigator.connection || null;
    return {
      cores: typeof navigator.hardwareConcurrency === 'number' ? navigator.hardwareConcurrency : null,
      memory: typeof navigator.deviceMemory === 'number' ? navigator.deviceMemory : null,
      network: connection && connection.effectiveType ? connection.effectiveType : null,
      saveData: Boolean(connection && connection.saveData)
    };
  }

  static tier(base, hardware) {
    if (Device.lowPower || base.form === 'tv') return 'low';
    const small = (hardware.cores !== null && hardware.cores <= 4) || (hardware.memory !== null && hardware.memory <= 3);
    if (base.form === 'phone' && small) return 'low';
    if (base.form === 'desktop' && (hardware.cores === null || hardware.cores >= 8)) return 'high';
    return 'mid';
  }

  static detect() {
    const base = Device.parse(Device.ua, Device.touchPoints);
    const hardware = Device.hardware();
    const screen = Device.screen();
    return {
      ...base,
      input: Media.matches('(pointer: coarse)') ? 'touch' : 'mouse',
      hover: Media.matches('(hover: hover)'),
      standalone: Media.matches('(display-mode: standalone)') || navigator.standalone === true,
      lowPower: Device.lowPower,
      dpr: screen.dpr,
      screen,
      hardware,
      tier: Device.tier(base, hardware)
    };
  }

  static apply() {
    const info = Device.info;
    const root = document.documentElement;
    Object.assign(root.dataset, { os: info.os, browser: info.browser, engine: info.engine, form: info.form, input: info.input, perf: info.lowPower ? 'low' : 'normal', tier: info.tier, size: info.screen.size, orientation: info.screen.orientation, hover: info.hover ? 'yes' : 'no' });
    root.toggleAttribute('data-standalone', info.standalone);
    root.toggleAttribute('data-inapp', info.inApp);
  }

  static init() {
    Device.apply();
    for (const q of Device.watched) Media.query(q).addEventListener('change', () => Device.refresh());
    if (navigator.connection && typeof navigator.connection.addEventListener === 'function') navigator.connection.addEventListener('change', () => Device.refresh());
    window.addEventListener('resize', () => Device.resized(), { passive: true });
  }

  static resized() {
    cancelAnimationFrame(Device.frame);
    Device.frame = requestAnimationFrame(() => {
      const before = Device.info.screen;
      const now = Device.screen();
      if (now.size === before.size && now.orientation === before.orientation && now.dpr === before.dpr) {
        Device.current.screen = now;
        return;
      }
      Device.refresh();
    });
  }

  static refresh() {
    Device.current = Device.detect();
    Device.apply();
    for (const listener of Device.listeners) listener(Device.current);
  }

  static onChange(listener) {
    Device.listeners.add(listener);
    return () => Device.listeners.delete(listener);
  }
}

class Compat {
  static checks = [
    ['dialog', () => typeof HTMLDialogElement === 'function' && typeof HTMLDialogElement.prototype.showModal === 'function'],
    ['animate', () => typeof Element.prototype.animate === 'function'],
    ['dvh', () => CSS.supports('height', '100dvh')],
    ['overscroll', () => CSS.supports('overscroll-behavior', 'none')],
    ['color-mix', () => CSS.supports('color', 'color-mix(in srgb, red 50%, blue)')],
    ['hasOwn', () => typeof Object.hasOwn === 'function'],
    ['replaceChildren', () => typeof Element.prototype.replaceChildren === 'function'],
    ['ResizeObserver', () => typeof ResizeObserver === 'function']
  ];
  static backKeys = new Set(['GoBack', 'BrowserBack', 'XF86Back']);
  static backCodes = new Set([461, 10009]);
  static isoLocal = /^(\d{4})-(\d{2})-(\d{2})(?:[ T](\d{2}):(\d{2})(?::(\d{2}))?)?$/;
  static german = /^(\d{1,2})\.(\d{1,2})\.(\d{4})(?:,?\s+(\d{1,2}):(\d{2})(?::(\d{2}))?)?$/;
  static frame = 0;
  static height = 0;
  static result = null;

  static get missing() {
    if (!Compat.result) {
      Compat.result = Compat.checks.filter(([, test]) => {
        try {
          return !test();
        } catch {
          return true;
        }
      }).map(([name]) => name);
    }
    return Compat.result;
  }

  static get supported() {
    return Compat.missing.length === 0;
  }

  static get painted() {
    return performance.getEntriesByName('first-contentful-paint').length > 0;
  }

  static init() {
    window.addEventListener('scroll', () => window.scrollTo(0, 0), { passive: true });
    const viewport = window.visualViewport;
    if (viewport) viewport.addEventListener('resize', () => Compat.resize(viewport), { passive: true });
    window.addEventListener('keydown', (event) => Compat.back(event), true);
  }

  static back(event) {
    if (!Compat.backKeys.has(event.key) && !Compat.backCodes.has(event.keyCode)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    (document.activeElement || document.body).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }));
  }

  static resize(viewport) {
    cancelAnimationFrame(Compat.frame);
    Compat.frame = requestAnimationFrame(() => {
      const height = Math.round(viewport.height);
      if (height === Compat.height) return;
      Compat.height = height;
      document.documentElement.style.setProperty('--app-h', `${height}px`);
    });
  }

  static local(year, month, day, hour = 0, minute = 0, second = 0) {
    const values = [year, month, day, hour, minute, second].map((part) => parseInt(part || '0', 10));
    const [y, m, d, h, min, s] = values;
    const date = new Date(y, m - 1, d, h, min, s);
    const exact = date.getFullYear() === y && date.getMonth() === m - 1 && date.getDate() === d && date.getHours() === h && date.getMinutes() === min;
    return exact ? date : null;
  }

  static date(value) {
    if (value instanceof Date) return Number.isNaN(value.getTime()) ? null : value;
    if (typeof value === 'number') return Compat.date(new Date(value));
    if (typeof value !== 'string') return null;
    const text = value.trim();
    const iso = text.match(Compat.isoLocal);
    if (iso) return Compat.local(...iso.slice(1));
    const german = text.match(Compat.german);
    if (german) return Compat.local(german[3], german[2], german[1], german[4], german[5], german[6]);
    return Compat.date(new Date(text));
  }

  static showUnsupported() {
    const target = document.querySelector('[data-role="page"]') || document.body;
    Dom.clear(target);
    target.append(Dom.el('div', { class: 'empty', role: 'alert' }, [
      Dom.el('p', { class: 'empty__title', text: 'Dieser Browser wird nicht unterstützt' }),
      Dom.el('p', { text: 'Bitte aktualisiere deinen Browser oder öffne die App in einem aktuellen Safari, Chrome, Edge oder Firefox.' })
    ]));
  }
}

class BackGesture {
  static stack = [];
  static armed = false;
  static leaving = false;
  static bound = false;
  static onRoute = null;

  static bind() {
    if (BackGesture.bound) return;
    BackGesture.bound = true;
    if ('scrollRestoration' in history) history.scrollRestoration = 'manual';
    window.addEventListener('popstate', () => BackGesture.onPop());
  }

  static push(onBack) {
    BackGesture.bind();
    const entry = { onBack };
    BackGesture.stack.push(entry);
    BackGesture.sync();
    return entry;
  }

  static release(entry) {
    const index = BackGesture.stack.indexOf(entry);
    if (index === -1) return;
    BackGesture.stack.splice(index, 1);
    BackGesture.sync();
  }

  static drop() {
    const armed = BackGesture.armed && !BackGesture.leaving;
    BackGesture.stack = [];
    if (armed) BackGesture.armed = false;
    return armed;
  }

  static sync() {
    if (BackGesture.leaving) return;
    if (BackGesture.stack.length && !BackGesture.armed) {
      history.pushState({ layer: true }, '');
      BackGesture.armed = true;
    } else if (!BackGesture.stack.length && BackGesture.armed) {
      BackGesture.leaving = true;
      history.back();
    }
  }

  static onPop() {
    if (BackGesture.leaving) {
      BackGesture.leaving = false;
      BackGesture.armed = false;
      BackGesture.sync();
      return;
    }
    if (!BackGesture.armed) {
      if (BackGesture.onRoute) BackGesture.onRoute();
      return;
    }
    BackGesture.armed = false;
    const entry = BackGesture.stack.pop();
    if (entry) entry.onBack();
    BackGesture.sync();
  }
}

class Env {
  static localHosts = new Set(['', 'localhost', '127.0.0.1', '::1', '[::1]']);
  static privateHost = /^(10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)|\.(local|localhost|test)$/;

  static get development() {
    const host = location.hostname;
    return Env.localHosts.has(host) || Env.privateHost.test(host);
  }
}

class BrowserLock {
  static textTypes = new Set(['', 'text', 'search', 'email', 'password', 'tel', 'url', 'number']);
  static editKeys = new Set(['Backspace', 'Delete', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'Shift', 'CapsLock', 'Meta', 'Control', 'AltGraph', 'Dead', 'Process', 'Unidentified']);
  static editShortcuts = new Set(['a', 'c', 'v', 'x', 'z', 'y']);
  static devtoolsCodes = new Set(['KeyI', 'KeyJ', 'KeyC']);
  static blocked = ['contextmenu', 'dragstart', 'dragover', 'drop', 'webkitmouseforcewillbegin', 'webkitmouseforcedown', 'gesturestart', 'gesturechange', 'gestureend'];

  constructor() {
    this.bind();
  }

  bind() {
    const capture = { capture: true };
    const active = { capture: true, passive: false };
    document.addEventListener('keydown', (e) => { if (!this.allowsKey(e)) e.preventDefault(); }, capture);
    document.addEventListener('cancel', (e) => e.preventDefault(), capture);
    for (const type of BrowserLock.blocked) document.addEventListener(type, (e) => e.preventDefault(), active);
    for (const type of ['mousedown', 'auxclick']) document.addEventListener(type, (e) => { if (e.button === 1) e.preventDefault(); }, capture);
    document.addEventListener('click', (e) => { if (this.isModifiedLink(e)) e.preventDefault(); }, capture);
    document.addEventListener('wheel', (e) => { if (e.ctrlKey) e.preventDefault(); }, active);
    document.addEventListener('touchstart', () => {}, { capture: true, passive: true });
  }

  isModifiedLink(e) {
    return (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) && e.target instanceof Element && e.target.closest('a') !== null;
  }

  field(target) {
    if (!(target instanceof Element)) return null;
    const el = target.closest('input, textarea, [contenteditable="true"]');
    if (el instanceof HTMLInputElement && !BrowserLock.textTypes.has((el.getAttribute('type') || '').toLowerCase())) return null;
    return el;
  }

  isDevKey(e) {
    if (!Env.development) return false;
    const code = e.code || '';
    if (code === 'F12') return true;
    if ((e.metaKey || e.ctrlKey) && e.shiftKey && code === 'KeyR') return true;
    return BrowserLock.devtoolsCodes.has(code) && ((e.metaKey && e.altKey) || (e.ctrlKey && e.shiftKey));
  }

  allowsKey(e) {
    const key = e.key || '';
    if (this.isDevKey(e)) return true;
    if (e.isComposing) return true;
    const field = this.field(e.target);
    if (!field) return false;
    const altGraph = (typeof e.getModifierState === 'function' && e.getModifierState('AltGraph')) || (e.ctrlKey && e.altKey);
    if ((e.metaKey || e.ctrlKey) && !(altGraph && key.length === 1)) {
      return BrowserLock.editShortcuts.has(key.toLowerCase()) || key.startsWith('Arrow') || key === 'Backspace' || key === 'Delete';
    }
    if (key === 'Enter') return !(field instanceof HTMLInputElement);
    if (BrowserLock.editKeys.has(key)) return true;
    return key.length === 1;
  }
}

class Animate {
  static running = new WeakMap();

  static get reduced() {
    return Media.matches('(prefers-reduced-motion: reduce)') || Device.info.lowPower;
  }

  static ms(token) {
    const value = Tokens.ms(Animate.reduced ? '--dur-instant' : token);
    return value > 0 ? value : Tokens.ms('--dur-base');
  }

  static easing(token) {
    const value = Tokens.get(token) || Tokens.get('--ease-standard');
    return value.startsWith('cubic-bezier') || value.startsWith('linear') ? value : 'ease';
  }

  static stop(el) {
    const current = Animate.running.get(el);
    if (!current) return;
    Animate.running.delete(el);
    current.cancel();
  }

  static run(el, keyframes, { duration, easing, delay = 0 }) {
    if (!(el instanceof Element)) return Promise.resolve(false);
    Animate.stop(el);
    if (!el.isConnected || duration <= 0) return Promise.resolve(true);
    let animation;
    try {
      animation = el.animate(keyframes, { duration, easing, delay, fill: 'both' });
    } catch {
      return Promise.resolve(true);
    }
    Animate.running.set(el, animation);
    return animation.finished.then(
      () => {
        if (Animate.running.get(el) !== animation) return false;
        Animate.running.delete(el);
        animation.cancel();
        return true;
      },
      () => false
    );
  }

  static show(el, { duration = '--dur-base', y = 0, scale = 1, delay = 0 } = {}) {
    if (!(el instanceof Element)) return Promise.resolve(false);
    el.hidden = false;
    const moving = !Animate.reduced && (y !== 0 || scale !== 1);
    const from = { opacity: 0, transform: moving ? `translateY(${y}px) scale(${scale})` : 'none' };
    const to = { opacity: 1, transform: 'none' };
    return Animate.run(el, [from, to], { duration: Animate.ms(duration), easing: Animate.easing('--ease-enter'), delay });
  }

  static hide(el, { duration = '--dur-fast' } = {}) {
    if (!(el instanceof Element)) return Promise.resolve(false);
    if (el.hidden) return Promise.resolve(true);
    return Animate.run(el, [{ opacity: 1 }, { opacity: 0 }], { duration: Animate.ms(duration), easing: Animate.easing('--ease-exit') }).then((done) => {
      if (done) el.hidden = true;
      return done;
    });
  }

  static collapse(el, open, { duration = '--dur-base' } = {}) {
    if (!(el instanceof Element)) return Promise.resolve(false);
    if (open) el.hidden = false;
    const height = el.scrollHeight;
    const frames = open ? [{ height: '0px' }, { height: `${height}px` }] : [{ height: `${height}px` }, { height: '0px' }];
    el.style.overflow = 'hidden';
    return Animate.run(el, frames, { duration: Animate.ms(duration), easing: Animate.easing('--ease-standard') }).then((done) => {
      if (!Animate.running.has(el)) el.style.overflow = '';
      if (done && !open) el.hidden = true;
      return done;
    });
  }

  static stagger(list, { duration = '--dur-base', y = 8, step = 30, max = 5 } = {}) {
    const items = Array.from(list).filter((item) => item instanceof Element).slice(0, max);
    return Promise.all(items.map((item, index) => Animate.show(item, { duration, y, delay: Animate.reduced ? 0 : index * step })));
  }
}

class Store {
  constructor(prefix) {
    this.prefix = prefix;
  }

  key(name) {
    return `${this.prefix}:${name}`;
  }

  get(name, fallback = null) {
    try {
      const raw = localStorage.getItem(this.key(name));
      return raw === null ? fallback : JSON.parse(raw);
    } catch {
      return fallback;
    }
  }

  set(name, value) {
    try {
      localStorage.setItem(this.key(name), JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  }

  remove(name) {
    try {
      localStorage.removeItem(this.key(name));
      return true;
    } catch {
      return false;
    }
  }
}

class ApiError extends Error {
  constructor(status, code, message, fields = {}) {
    super(message);
    this.status = status;
    this.code = code;
    this.fields = fields;
  }
}

class Api {
  static timeout = 15000;
  static retryDelay = 800;
  static maxBody = 2 * 1024 * 1024;
  static encoder = new TextEncoder();
  static csrfPattern = /(?:^|;\s*)(?:__Host-)?csrf=([^;]+)/;
  static fallback = 'Das hat nicht geklappt. Bitte erneut versuchen.';

  constructor(base = '/api') {
    this.base = base;
    this.pending = new Map();
    this.latest = new Map();
    this.onUnauthorized = null;
  }

  get token() {
    const match = document.cookie.match(Api.csrfPattern);
    return match ? decodeURIComponent(match[1]) : '';
  }

  get(path, options) {
    return this.request('GET', path, undefined, options);
  }

  post(path, body, options) {
    return this.request('POST', path, body, options);
  }

  put(path, body, options) {
    return this.request('PUT', path, body, options);
  }

  patch(path, body, options) {
    return this.request('PATCH', path, body, options);
  }

  delete(path, options) {
    return this.request('DELETE', path, undefined, options);
  }

  asset(path) {
    return fetch(path, { credentials: 'same-origin' });
  }

  upload(path, file, { onProgress = null, timeout = 120000 } = {}) {
    if (!navigator.onLine) return Promise.reject(new ApiError(0, 'offline', 'Keine Internetverbindung.'));
    if (file.size > Api.maxBody) return Promise.reject(new ApiError(413, 'too_large', 'Die Datei ist zu groß.'));
    return new Promise((resolve, reject) => {
      const request = new XMLHttpRequest();
      request.open('POST', `${this.base}${path}`);
      request.timeout = timeout;
      request.setRequestHeader('Accept', 'application/json');
      request.setRequestHeader('Content-Type', file.type || 'application/octet-stream');
      request.setRequestHeader('X-CSRF-Token', this.token);
      if (onProgress) {
        request.upload.addEventListener('progress', (e) => {
          if (e.lengthComputable) onProgress(e.loaded / e.total);
        });
      }
      request.addEventListener('load', () => {
        let data = null;
        try {
          data = (request.getResponseHeader('content-type') || '').includes('application/json') ? JSON.parse(request.responseText) : null;
        } catch {
          data = null;
        }
        if (request.status >= 200 && request.status < 300) resolve(data);
        else reject(this.failure(request.status, data));
      });
      request.addEventListener('timeout', () => reject(new ApiError(0, 'timeout', 'Der Server antwortet nicht. Bitte erneut versuchen.')));
      request.addEventListener('error', () => reject(new ApiError(0, 'network', 'Server nicht erreichbar. Bitte Verbindung prüfen.')));
      request.send(file);
    });
  }

  static retryable(error) {
    return error.code === 'network' || error.code === 'timeout' || [502, 503, 504].includes(error.status);
  }

  static message(error) {
    return error instanceof ApiError ? error.message : Api.fallback;
  }

  async request(method, path, body, { key = null, timeout = Api.timeout } = {}) {
    const ticket = {};
    if (key) this.latest.set(key, ticket);
    const attempts = method === 'GET' ? 2 : 1;
    try {
      for (let attempt = 1; ; attempt += 1) {
        try {
          return await this.send(method, path, body, key, timeout);
        } catch (error) {
          if (attempt >= attempts || !Api.retryable(error)) throw error;
          await new Promise((resolve) => setTimeout(resolve, Api.retryDelay));
          if (key && this.latest.get(key) !== ticket) throw new ApiError(0, 'aborted', 'Abgebrochen.');
        }
      }
    } finally {
      if (key && this.latest.get(key) === ticket) this.latest.delete(key);
    }
  }

  static payload(body) {
    if (body === undefined) return undefined;
    const text = JSON.stringify(body);
    if (text.length * 3 > Api.maxBody && Api.encoder.encode(text).length > Api.maxBody) throw new ApiError(413, 'too_large', 'Die Anfrage ist zu groß.');
    return text;
  }

  async send(method, path, body, key, timeout) {
    if (!navigator.onLine) throw new ApiError(0, 'offline', 'Keine Internetverbindung.');
    const payload = Api.payload(body);
    const controller = new AbortController();
    if (key) {
      const previous = this.pending.get(key);
      if (previous) previous.abort('replaced');
      this.pending.set(key, controller);
    }
    const timer = setTimeout(() => controller.abort('timeout'), timeout);
    const headers = { Accept: 'application/json' };
    if (body !== undefined) headers['Content-Type'] = 'application/json';
    if (method !== 'GET') headers['X-CSRF-Token'] = this.token;
    try {
      const response = await fetch(`${this.base}${path}`, {
        method,
        headers,
        body: payload,
        credentials: 'same-origin',
        cache: 'no-store',
        signal: controller.signal
      });
      const data = await this.parse(response);
      if (controller.signal.aborted) throw controller.signal.reason === 'timeout' ? new ApiError(0, 'timeout', 'Der Server antwortet nicht. Bitte erneut versuchen.') : new ApiError(0, 'aborted', 'Abgebrochen.');
      if (!response.ok) throw this.failure(response.status, data);
      return data;
    } catch (error) {
      if (error instanceof ApiError) throw error;
      if (controller.signal.reason === 'timeout') throw new ApiError(0, 'timeout', 'Der Server antwortet nicht. Bitte erneut versuchen.');
      if (controller.signal.aborted) throw new ApiError(0, 'aborted', 'Abgebrochen.');
      throw new ApiError(0, 'network', 'Server nicht erreichbar. Bitte Verbindung prüfen.');
    } finally {
      clearTimeout(timer);
      if (key && this.pending.get(key) === controller) this.pending.delete(key);
    }
  }

  async parse(response) {
    if (response.status === 204) return null;
    if (!(response.headers.get('content-type') || '').includes('application/json')) return null;
    try {
      return await response.json();
    } catch {
      return null;
    }
  }

  failure(status, data) {
    const error = data && typeof data.error === 'object' && data.error ? data.error : {};
    if (status === 401 && error.code === 'unauthorized' && this.onUnauthorized) this.onUnauthorized();
    return new ApiError(status, error.code || 'http', error.message || Api.fallback, error.fields || {});
  }
}

class Format {
  static locale = 'de-DE';
  static cache = new Map();
  static types = { number: Intl.NumberFormat, date: Intl.DateTimeFormat, relative: Intl.RelativeTimeFormat };
  static units = [['year', 31536000], ['month', 2592000], ['week', 604800], ['day', 86400], ['hour', 3600], ['minute', 60], ['second', 1]];
  static sizes = ['B', 'KB', 'MB', 'GB', 'TB'];

  static formatter(kind, options) {
    const key = `${kind}:${JSON.stringify(options)}`;
    if (!Format.cache.has(key)) Format.cache.set(key, new Format.types[kind](Format.locale, options));
    return Format.cache.get(key);
  }

  static number(value, digits = 0) {
    const number = Number(value);
    if (value === null || value === '' || !Number.isFinite(number)) return '–';
    return Format.formatter('number', { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(number);
  }

  static euro(value) {
    const number = Number(value);
    if (value === null || value === '' || !Number.isFinite(number)) return '–';
    return Format.formatter('number', { style: 'currency', currency: 'EUR' }).format(number);
  }

  static date(value) {
    const date = Compat.date(value);
    return date ? Format.formatter('date', { day: '2-digit', month: '2-digit', year: 'numeric' }).format(date) : '–';
  }

  static time(value) {
    const date = Compat.date(value);
    return date ? Format.formatter('date', { hour: '2-digit', minute: '2-digit' }).format(date) : '–';
  }

  static dateTime(value) {
    const date = Compat.date(value);
    return date ? `${Format.date(date)}, ${Format.time(date)} Uhr` : '–';
  }

  static relative(value, now = Date.now()) {
    const date = Compat.date(value);
    if (!date) return '–';
    const seconds = Math.round((date.getTime() - now) / 1000);
    const [unit, size] = Format.units.find(([, length]) => Math.abs(seconds) >= length) || Format.units[Format.units.length - 1];
    return Format.formatter('relative', { numeric: 'auto' }).format(Math.round(seconds / size), unit);
  }

  static bytes(value) {
    let size = Number(value);
    if (!Number.isFinite(size) || size < 0) return '–';
    let index = 0;
    while (size >= 1024 && index < Format.sizes.length - 1) {
      size /= 1024;
      index += 1;
    }
    return `${Format.number(size, index ? 1 : 0)} ${Format.sizes[index]}`;
  }
}

class Clipboard {
  static async copy(text) {
    const value = String(text);
    if (navigator.clipboard && window.isSecureContext) {
      try {
        await navigator.clipboard.writeText(value);
        return true;
      } catch {
        return Clipboard.fallback(value);
      }
    }
    return Clipboard.fallback(value);
  }

  static fallback(value) {
    const area = Dom.el('textarea', { class: 'clipboard', readonly: true, 'aria-hidden': 'true', tabindex: '-1' });
    area.value = value;
    document.body.append(area);
    area.select();
    let copied = false;
    try {
      copied = document.execCommand('copy');
    } catch {
      copied = false;
    }
    area.remove();
    return copied;
  }
}

class Connection {
  constructor(bar) {
    this.bar = bar;
    if (!this.bar) return;
    window.addEventListener('online', () => this.sync());
    window.addEventListener('offline', () => this.sync());
    if (!navigator.onLine) this.sync();
  }

  sync() {
    if (navigator.onLine) Animate.hide(this.bar);
    else Animate.show(this.bar, { duration: '--dur-fast' });
  }
}

class Layout {
  static breakpoints = { sm: 640, md: 768, lg: 1024, xl: 1280, '2xl': 1536 };

  static is(name) {
    const width = Layout.breakpoints[name];
    return width !== undefined && Media.matches(`(min-width: ${width}px)`);
  }
}

class Theme {
  static modes = ['light', 'dark', 'system'];

  constructor(store) {
    this.store = store;
    this.mode = 'system';
    this.metas = Array.from(document.querySelectorAll('meta[name="theme-color"]'), (meta) => ({
      meta,
      color: meta.getAttribute('content') || '',
      scheme: (meta.getAttribute('media') || '').includes('dark') ? 'dark' : 'light'
    }));
    this.apply(this.store.get('theme', 'system'), false);
  }

  apply(mode, save = true) {
    if (!Theme.modes.includes(mode)) mode = 'system';
    if (mode === this.mode) return;
    this.mode = mode;
    if (mode === 'system') document.documentElement.removeAttribute('data-theme');
    else document.documentElement.dataset.theme = mode;
    if (save) this.store.set('theme', mode);
    this.syncBrowserColor();
  }

  get effective() {
    if (this.mode !== 'system') return this.mode;
    return Media.matches('(prefers-color-scheme: dark)') ? 'dark' : 'light';
  }

  syncBrowserColor() {
    const forced = this.metas.find((item) => item.scheme === this.mode);
    for (const item of this.metas) item.meta.setAttribute('content', forced ? forced.color : item.color);
  }

  toggle() {
    this.apply(this.effective === 'dark' ? 'light' : 'dark');
  }
}

class Layer {
  constructor() {
    this.timers = new Map();
  }

  schedule(key, fn, ms) {
    this.unschedule(key);
    this.timers.set(key, setTimeout(() => {
      this.timers.delete(key);
      fn();
    }, ms));
  }

  unschedule(key) {
    const timer = this.timers.get(key);
    if (timer === undefined) return;
    clearTimeout(timer);
    this.timers.delete(key);
  }

  closeButton(action, className) {
    return Dom.el('button', { class: className, type: 'button', 'aria-label': 'Schließen', dataset: { action }, text: '×' });
  }

  delegate(root, handlers) {
    root.addEventListener('click', (e) => {
      const btn = Dom.closest(e);
      if (!btn) return;
      const handler = handlers[btn.dataset.action];
      if (handler) handler(btn, e);
    });
  }
}

class Modal extends Layer {
  static removed = 'removed';

  constructor() {
    super();
    this.dialog = null;
    this.opener = null;
    this.pending = null;
    this.back = null;
  }

  get isOpen() {
    return this.dialog !== null;
  }

  build({ title, body, actions, size }) {
    const header = Dom.el('div', { class: 'modal__header' }, [Dom.el('h2', { class: 'modal__title', text: title }), this.closeButton('modal-close', 'btn btn--ghost btn--icon')]);
    const bodyEl = Dom.el('div', { class: 'modal__body' }, body);
    const footer = Dom.el('div', { class: 'modal__footer' }, actions);
    return Dom.el('dialog', { class: 'modal', dataset: { size } }, [header, bodyEl, footer]);
  }

  actions({ ok, cancel, danger, form = null }) {
    const variant = `btn ${danger ? 'btn--danger' : 'btn--primary'}`;
    return {
      cancelBtn: Dom.el('button', { class: 'btn btn--secondary', type: 'button', dataset: { action: 'modal-close' }, text: cancel }),
      okBtn: form ? Dom.el('button', { class: variant, type: 'submit', form, text: ok }) : Dom.el('button', { class: variant, type: 'button', dataset: { action: 'modal-ok' }, text: ok })
    };
  }

  open({ title, body = [], actions = [], size = 'md', focus = null, onCancel = null, onOk = null }) {
    this.closeNow();
    this.opener = document.activeElement;
    const dialog = this.build({ title, body, actions, size });
    const cancel = () => (onCancel ? onCancel() : this.close());
    this.dialog = dialog;
    document.body.append(dialog);
    dialog.addEventListener('cancel', (e) => { e.preventDefault(); cancel(); });
    dialog.addEventListener('keydown', (e) => { if (e.key === 'Escape') cancel(); });
    this.delegate(dialog, { 'modal-close': cancel, 'modal-ok': () => { if (onOk) onOk(); } });
    try {
      dialog.showModal();
    } catch {
      this.closeNow();
      return null;
    }
    this.back = BackGesture.push(cancel);
    Animate.show(dialog, { duration: '--dur-slow', scale: 0.98 });
    const target = focus || dialog.querySelector('input, textarea, [data-action="modal-ok"]');
    if (target instanceof HTMLElement) target.focus({ preventScroll: true });
    return dialog;
  }

  closeNow() {
    const dialog = this.dialog;
    if (!dialog) return;
    this.dialog = null;
    const pending = this.pending;
    this.pending = null;
    if (pending) pending();
    if (Popover.current && dialog.contains(Popover.current.panel)) Popover.current.close({ focus: false });
    if (this.back) BackGesture.release(this.back);
    this.back = null;
    Animate.stop(dialog);
    if (dialog.open) dialog.close();
    dialog.remove();
    if (this.opener instanceof HTMLElement && this.opener.isConnected) this.opener.focus({ preventScroll: true });
    this.opener = null;
  }

  close() {
    const dialog = this.dialog;
    if (!dialog) return Promise.resolve(false);
    return Animate.hide(dialog, { duration: '--dur-base' }).then((done) => {
      if (this.dialog === dialog) this.closeNow();
      return done;
    });
  }

  ask({ title, size = 'sm', ok, cancel, danger = false, cancelValue, build }) {
    return new Promise((resolve) => {
      let settled = false;
      const finish = (value) => {
        if (settled) return;
        settled = true;
        this.pending = null;
        resolve(value);
        this.close();
      };
      const { body, focus = null, onOk, form = null } = build(finish);
      const { cancelBtn, okBtn } = this.actions({ ok, cancel, danger, form });
      const dialog = this.open({
        title,
        size,
        body,
        actions: [cancelBtn, okBtn],
        focus: focus || (danger ? cancelBtn : okBtn),
        onCancel: () => finish(cancelValue),
        onOk
      });
      if (!dialog) {
        finish(cancelValue);
        return;
      }
      this.pending = () => finish(cancelValue);
    });
  }

  confirm({ title, text, ok = 'Bestätigen', cancel = 'Abbrechen', danger = false }) {
    return this.ask({
      title,
      ok,
      cancel,
      danger,
      cancelValue: false,
      build: (finish) => ({ body: [Dom.el('p', { text })], onOk: () => finish(true) })
    });
  }

  form({ title, fields, values = null, ok = 'Speichern', cancel = 'Abbrechen', submit, remove = null }) {
    return this.ask({
      title,
      size: 'md',
      ok,
      cancel,
      cancelValue: null,
      build: (finish) => {
        const element = Form.build(fields);
        const form = new Form(element, { submit: async (data) => finish((await submit(data)) ?? data) });
        if (values) form.fill(values);
        const body = remove ? [element, this.removal(form, remove, finish)] : [element];
        return { body, form: element.id, focus: element.querySelector('input:not([type="hidden"]), textarea, button') };
      }
    });
  }

  removal(form, remove, finish) {
    const button = Dom.el('button', { class: 'btn btn--ghost btn--sm', type: 'button', text: 'Löschen' });
    button.addEventListener('click', async () => {
      if (button.dataset.armed !== 'true') {
        button.dataset.armed = 'true';
        button.className = 'btn btn--danger btn--sm';
        button.textContent = 'Wirklich löschen';
        return;
      }
      button.setAttribute('aria-busy', 'true');
      try {
        await remove();
        finish(Modal.removed);
      } catch (error) {
        button.removeAttribute('aria-busy');
        form.message(Api.message(error));
      }
    });
    return Dom.el('div', { class: 'form-actions' }, [button]);
  }

  prompt({ title, label, value = '', ok = 'Übernehmen', cancel = 'Abbrechen', validate = null }) {
    return this.ask({
      title,
      ok,
      cancel,
      cancelValue: null,
      build: (finish) => {
        const input = Dom.el('input', { class: 'input', type: 'text', id: 'modal-prompt', value, autocomplete: 'off' });
        const error = Dom.el('p', { class: 'field__error', id: 'modal-prompt-error', hidden: true });
        const field = Dom.el('div', { class: 'field' }, [Dom.el('label', { class: 'field__label', for: 'modal-prompt', text: label }), input, error]);
        const submit = () => {
          let message = null;
          try {
            message = typeof validate === 'function' ? validate(input.value) : null;
          } catch {
            message = 'Eingabe konnte nicht geprüft werden.';
          }
          if (message) {
            error.textContent = message;
            error.hidden = false;
            input.setAttribute('aria-invalid', 'true');
            input.setAttribute('aria-describedby', 'modal-prompt-error');
            input.focus({ preventScroll: true });
            return;
          }
          finish(input.value);
        };
        input.addEventListener('keydown', (e) => {
          if (e.key !== 'Enter') return;
          e.preventDefault();
          submit();
        });
        return { body: [field], focus: input, onOk: submit };
      }
    });
  }
}

class Toast extends Layer {
  static tones = ['info', 'success', 'warning', 'danger'];

  constructor(region) {
    super();
    this.region = region;
    this.max = 3;
    this.durations = { info: 4000, success: 4000, warning: 6000, danger: 0 };
    if (this.region) this.delegate(this.region, { 'toast-close': (btn) => this.dismiss(btn.closest('.toast')) });
  }

  show(text, tone = 'info') {
    if (!this.region) return null;
    if (!Toast.tones.includes(tone)) tone = 'info';
    const active = Array.from(this.region.children).filter((item) => !item.dataset.leaving);
    for (const old of active.slice(0, Math.max(0, active.length - this.max + 1))) this.dismiss(old);
    const el = Dom.el('div', { class: 'toast', role: tone === 'danger' ? 'alert' : 'status', dataset: { tone } }, [Dom.el('span', { class: 'toast__text', text }), this.closeButton('toast-close', 'toast__close')]);
    this.region.append(el);
    Animate.show(el, { y: 8 });
    const ms = this.durations[tone];
    if (!ms) return el;
    const start = () => this.schedule(el, () => this.dismiss(el), ms);
    const pause = () => this.unschedule(el);
    el.addEventListener('pointerenter', pause);
    el.addEventListener('pointerleave', start);
    el.addEventListener('focusin', pause);
    el.addEventListener('focusout', start);
    start();
    return el;
  }

  dismiss(el) {
    if (!(el instanceof Element)) return Promise.resolve(false);
    this.unschedule(el);
    if (!el.isConnected || el.dataset.leaving) return Promise.resolve(false);
    el.dataset.leaving = 'true';
    return Animate.hide(el).then((done) => {
      if (done) el.remove();
      return done;
    });
  }
}

class View {
  constructor(app, params = {}) {
    this.app = app;
    this.params = params;
  }

  get title() {
    return '';
  }

  get actions() {
    return {};
  }

  async build() {
    return Dom.el('div');
  }

  leave() {}
}

class Router {
  constructor(app, outlet) {
    this.app = app;
    this.outlet = outlet;
    this.routes = [];
    this.fallback = View;
    this.view = null;
    this.ticket = 0;
    this.base = document.title;
  }

  add(pattern, view, { auth = false, role = null, params = {} } = {}) {
    const keys = [];
    const source = pattern.replace(/\/:([a-z_]+)/gi, (_, key) => {
      keys.push(key);
      return '/([^/]+)';
    });
    this.routes.push({ view, keys, auth, role, params, regex: new RegExp(`^${source === '/' ? '' : source}/?$`) });
    return this;
  }

  missing(view) {
    this.fallback = view;
    return this;
  }

  start() {
    BackGesture.onRoute = () => this.render();
    BackGesture.bind();
    document.addEventListener('click', (e) => this.intercept(e));
    return this.render();
  }

  intercept(e) {
    if (e.defaultPrevented) return;
    const link = Dom.closest(e, 'a[href]');
    if (!link || link.target || link.hasAttribute('download') || link.hasAttribute('data-external')) return;
    const url = new URL(link.href, location.href);
    if (url.origin !== location.origin || url.pathname.startsWith('/api/')) return;
    e.preventDefault();
    this.go(url.pathname + url.search);
  }

  go(path, { replace = false } = {}) {
    if (this.dismiss()) history.replaceState(null, '', path);
    else if (path !== location.pathname + location.search) history[replace ? 'replaceState' : 'pushState'](null, '', path);
    return this.render();
  }

  dismiss() {
    const layered = BackGesture.drop();
    if (Popover.current) Popover.current.close({ focus: false });
    this.app.ui.modal.closeNow();
    return layered;
  }

  match(path) {
    for (const route of this.routes) {
      const found = path.match(route.regex);
      if (!found) continue;
      try {
        return { route, params: Object.fromEntries(route.keys.map((key, index) => [key, decodeURIComponent(found[index + 1])])) };
      } catch {
        break;
      }
    }
    return { route: { view: this.fallback, auth: false, role: null, params: {} }, params: {} };
  }

  async render() {
    const ticket = ++this.ticket;
    const { route, params } = this.match(location.pathname);
    const user = this.app.auth.account;
    if (route.auth && !user) return this.go(Auth.entry(), { replace: true });
    if (route.role && (!user || user.role !== route.role)) {
      this.app.ui.toast.show('Keine Berechtigung für diese Seite.', 'warning');
      return this.go('/', { replace: true });
    }
    const view = new route.view(this.app, { ...Object.fromEntries(new URLSearchParams(location.search)), ...params, ...route.params });
    let node;
    try {
      node = await view.build();
    } catch (error) {
      node = this.failure(error);
    }
    if (ticket !== this.ticket) {
      view.leave();
      return;
    }
    if (this.view) this.view.leave();
    this.view = view;
    Dom.clear(this.outlet).append(node);
    document.title = view.title ? `${view.title} · ${this.base}` : this.base;
    this.mark();
    const main = this.outlet.closest('.shell-main');
    if (main) main.scrollTop = 0;
    Animate.show(this.outlet, { y: 6 });
  }

  failure(error) {
    return UI.failure(error, () => this.render());
  }

  mark() {
    const path = location.pathname;
    for (const link of document.querySelectorAll('a[data-nav]')) {
      const href = link.getAttribute('href');
      const active = href === path || (href !== '/' && path.startsWith(`${href}/`));
      if (active) link.setAttribute('aria-current', 'page');
      else link.removeAttribute('aria-current');
    }
  }
}

class Popover extends Layer {
  static current = null;
  static gap = 4;
  static margin = 8;

  constructor(anchor, panel) {
    super();
    this.anchor = anchor;
    this.panel = panel;
    this.panel.hidden = true;
    this.panel.classList.add('popover');
    this.anchor.setAttribute('aria-expanded', 'false');
    this.shown = false;
    this.back = null;
    this.outside = (e) => {
      if (!this.panel.contains(e.target) && !this.anchor.contains(e.target)) this.close({ focus: false });
    };
    this.drift = (e) => {
      if (!(e.target instanceof Node) || !this.panel.contains(e.target)) this.close({ focus: false });
    };
  }

  get isOpen() {
    return this.shown;
  }

  toggle() {
    if (this.isOpen) this.close();
    else this.open();
  }

  place() {
    const rect = this.anchor.getBoundingClientRect();
    const { innerWidth, innerHeight } = window;
    const below = innerHeight - rect.bottom;
    const up = below < 260 && rect.top > below;
    const left = Math.max(Popover.margin, Math.min(rect.left, innerWidth - Popover.margin - rect.width));
    const values = {
      '--popover-left': `${left}px`,
      '--popover-min-w': `${rect.width}px`,
      '--popover-max-w': `${innerWidth - left - Popover.margin}px`,
      '--popover-max-h': `${Math.max(120, (up ? rect.top : below) - Popover.gap - Popover.margin)}px`,
      '--popover-top': up ? 'auto' : `${rect.bottom + Popover.gap}px`,
      '--popover-bottom': up ? `${innerHeight - rect.top + Popover.gap}px` : 'auto'
    };
    for (const [name, value] of Object.entries(values)) this.panel.style.setProperty(name, value);
    this.panel.dataset.side = up ? 'top' : 'bottom';
    return up;
  }

  open() {
    if (this.isOpen) return;
    if (Popover.current) Popover.current.close({ focus: false });
    Popover.current = this;
    const up = this.place();
    this.shown = true;
    this.anchor.setAttribute('aria-expanded', 'true');
    Animate.show(this.panel, { y: up ? 4 : -4 });
    this.back = BackGesture.push(() => this.close());
    document.addEventListener('pointerdown', this.outside, true);
    document.addEventListener('scroll', this.drift, { capture: true, passive: true });
    window.addEventListener('resize', this.drift, { passive: true });
    this.opened();
  }

  close({ focus = true } = {}) {
    if (!this.isOpen) return;
    if (Popover.current === this) Popover.current = null;
    document.removeEventListener('pointerdown', this.outside, true);
    document.removeEventListener('scroll', this.drift, { capture: true });
    window.removeEventListener('resize', this.drift);
    if (this.back) BackGesture.release(this.back);
    this.back = null;
    this.shown = false;
    Animate.hide(this.panel);
    this.anchor.setAttribute('aria-expanded', 'false');
    if (focus) this.anchor.focus({ preventScroll: true });
  }

  opened() {}

  keep(e) {
    e.preventDefault();
    e.stopPropagation();
  }
}

class Select extends Popover {
  constructor(spec, id) {
    const button = Dom.el('button', { class: 'input select', type: 'button', id, 'aria-haspopup': 'listbox', 'aria-controls': `${id}-list` });
    const list = Dom.el('ul', { class: 'listbox', role: 'listbox', id: `${id}-list`, tabindex: '-1', 'aria-label': spec.label });
    super(button, list);
    this.choices = [...(spec.required ? [] : [{ value: '', label: 'Keine Auswahl' }]), ...(spec.options || [])];
    this.placeholder = spec.placeholder || 'Bitte wählen';
    this.input = Dom.el('input', { type: 'hidden', name: spec.name, required: Boolean(spec.required) });
    this.active = 0;
    this.typed = '';
    this.typedAt = 0;
    list.append(...this.choices.map((choice, index) => Dom.el('li', { role: 'option', id: `${id}-option-${index}`, dataset: { index: String(index) }, text: choice.label })));
    this.element = Dom.el('div', { class: 'select-field' }, [button, this.input, list]);
    button.addEventListener('click', () => this.toggle());
    button.addEventListener('keydown', (e) => this.key(e));
    list.addEventListener('keydown', (e) => this.key(e));
    list.addEventListener('click', (e) => {
      const item = e.target.closest('[role="option"]');
      if (item) this.choose(Number(item.dataset.index));
    });
    this.input.addEventListener('change', () => this.show());
    this.input.value = spec.value ?? '';
    this.show();
  }

  get index() {
    return this.choices.findIndex((choice) => choice.value === this.input.value);
  }

  show() {
    const choice = this.choices[this.index];
    const empty = this.input.value === '';
    this.anchor.textContent = empty ? this.placeholder : choice ? choice.label : this.input.value;
    this.anchor.classList.toggle('select--empty', empty);
    for (const item of this.panel.children) item.setAttribute('aria-selected', String(Number(item.dataset.index) === this.index));
  }

  opened() {
    this.move(Math.max(0, this.index));
    this.panel.focus({ preventScroll: true });
  }

  move(index) {
    this.active = Math.max(0, Math.min(this.choices.length - 1, index));
    const item = this.panel.children[this.active];
    for (const option of this.panel.children) option.classList.toggle('is-active', option === item);
    if (!item) return;
    this.panel.setAttribute('aria-activedescendant', item.id);
    const top = item.offsetTop;
    const bottom = top + item.offsetHeight;
    if (top < this.panel.scrollTop) this.panel.scrollTop = top;
    else if (bottom > this.panel.scrollTop + this.panel.clientHeight) this.panel.scrollTop = bottom - this.panel.clientHeight;
  }

  choose(index) {
    const choice = this.choices[index];
    if (!choice) return;
    this.input.value = choice.value;
    this.show();
    this.close();
  }

  key(e) {
    const open = this.isOpen;
    if (e.key === 'Tab') {
      if (open) this.close({ focus: false });
      return;
    }
    const keys = {
      ArrowDown: () => (open ? this.move(this.active + 1) : this.open()),
      ArrowUp: () => (open ? this.move(this.active - 1) : this.open()),
      Home: () => open && this.move(0),
      End: () => open && this.move(this.choices.length - 1),
      Enter: () => (open ? this.choose(this.active) : this.open()),
      ' ': () => (open ? this.choose(this.active) : this.open()),
      Escape: () => this.close()
    };
    if (keys[e.key] && (open || e.key !== 'Escape')) {
      this.keep(e);
      keys[e.key]();
      return;
    }
    if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) this.find(e.key.toLowerCase());
  }

  find(letter) {
    const now = Date.now();
    const fresh = now - this.typedAt > 700;
    this.typed = fresh ? letter : this.typed + letter;
    this.typedAt = now;
    const start = (this.isOpen ? this.active : Math.max(0, this.index)) + (fresh ? 1 : 0);
    const count = this.choices.length;
    for (let step = 0; step < count; step += 1) {
      const index = (start + step) % count;
      if (!this.choices[index].label.toLowerCase().startsWith(this.typed)) continue;
      if (this.isOpen) this.move(index);
      else {
        this.input.value = this.choices[index].value;
        this.show();
      }
      return;
    }
  }
}

class DatePicker extends Popover {
  static weekdays = ['Mo', 'Di', 'Mi', 'Do', 'Fr', 'Sa', 'So'];
  static invalid = 'Ungültiges Datum.';

  constructor(spec, id) {
    const toggle = Dom.el('button', { class: 'btn btn--secondary btn--icon', type: 'button', 'aria-label': 'Kalender öffnen', 'aria-haspopup': 'dialog', text: '▦' });
    const panel = Dom.el('div', { class: 'calendar', role: 'dialog', 'aria-label': `${spec.label}: Datum wählen` });
    super(toggle, panel);
    this.text = Dom.el('input', { class: 'input', type: 'text', id, inputmode: 'numeric', placeholder: 'TT.MM.JJJJ', maxlength: 10 });
    this.input = Dom.el('input', { type: 'hidden', name: spec.name, required: Boolean(spec.required) });
    this.month = null;
    this.focus = null;
    this.element = Dom.el('div', { class: 'date-field' }, [this.text, toggle, this.input, panel]);
    toggle.addEventListener('click', () => this.toggle());
    this.text.addEventListener('input', () => this.read());
    this.input.addEventListener('change', () => this.show());
    panel.addEventListener('click', (e) => this.click(e));
    panel.addEventListener('keydown', (e) => this.key(e));
    this.input.value = spec.value ?? '';
    this.show();
  }

  static iso(date) {
    return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
  }

  static parse(text) {
    const german = text.match(/^(\d{1,2})\.(\d{1,2})\.(\d{4})$/);
    const iso = text.match(/^(\d{4})-(\d{2})-(\d{2})$/);
    if (german) return Compat.local(german[3], german[2], german[1]);
    return iso ? Compat.local(iso[1], iso[2], iso[3]) : null;
  }

  read() {
    const text = this.text.value.trim();
    const date = text ? DatePicker.parse(text) : null;
    this.input.value = date ? DatePicker.iso(date) : '';
    if (text && !date) this.input.dataset.invalid = DatePicker.invalid;
    else delete this.input.dataset.invalid;
  }

  show() {
    const date = DatePicker.parse(this.input.value);
    this.text.value = date ? Format.date(date) : '';
    delete this.input.dataset.invalid;
  }

  opened() {
    const date = DatePicker.parse(this.input.value) || new Date();
    this.focus = new Date(date.getFullYear(), date.getMonth(), date.getDate());
    this.render();
  }

  render() {
    const focus = this.focus;
    const first = new Date(focus.getFullYear(), focus.getMonth(), 1);
    const days = new Date(focus.getFullYear(), focus.getMonth() + 1, 0).getDate();
    const selected = this.input.value;
    const today = DatePicker.iso(new Date());
    const cells = Array.from({ length: (first.getDay() + 6) % 7 }, () => Dom.el('span'));
    for (let day = 1; day <= days; day += 1) {
      const iso = DatePicker.iso(new Date(focus.getFullYear(), focus.getMonth(), day));
      const current = day === focus.getDate();
      cells.push(Dom.el('button', { class: iso === today ? 'calendar__day is-today' : 'calendar__day', type: 'button', tabindex: current ? '0' : '-1', 'aria-pressed': String(iso === selected), 'aria-label': Format.date(iso), dataset: { day: iso }, text: String(day) }));
    }
    Dom.clear(this.panel).append(
      Dom.el('div', { class: 'calendar__head' }, [
        Dom.el('button', { class: 'btn btn--ghost btn--icon', type: 'button', 'aria-label': 'Voriger Monat', dataset: { step: '-1' }, text: '‹' }),
        Dom.el('span', { class: 'calendar__title', text: Format.formatter('date', { month: 'long', year: 'numeric' }).format(first) }),
        Dom.el('button', { class: 'btn btn--ghost btn--icon', type: 'button', 'aria-label': 'Nächster Monat', dataset: { step: '1' }, text: '›' })
      ]),
      Dom.el('div', { class: 'calendar__grid' }, [...DatePicker.weekdays.map((name) => Dom.el('span', { class: 'calendar__weekday', text: name })), ...cells])
    );
    const target = this.panel.querySelector('[tabindex="0"]');
    if (target) target.focus({ preventScroll: true });
  }

  shift(days, months = 0) {
    const focus = this.focus;
    const target = new Date(focus.getFullYear(), focus.getMonth() + months, 1);
    const last = new Date(target.getFullYear(), target.getMonth() + 1, 0).getDate();
    this.focus = months ? new Date(target.getFullYear(), target.getMonth(), Math.min(focus.getDate(), last)) : new Date(focus.getFullYear(), focus.getMonth(), focus.getDate() + days);
    this.render();
  }

  choose(iso) {
    this.input.value = iso;
    this.show();
    this.close({ focus: false });
    this.text.focus({ preventScroll: true });
  }

  click(e) {
    const day = e.target.closest('[data-day]');
    if (day) {
      this.choose(day.dataset.day);
      return;
    }
    const step = e.target.closest('[data-step]');
    if (step) this.shift(0, Number(step.dataset.step));
  }

  key(e) {
    const day = e.target.closest('[data-day]');
    const keys = {
      ArrowLeft: () => this.shift(-1),
      ArrowRight: () => this.shift(1),
      ArrowUp: () => this.shift(-7),
      ArrowDown: () => this.shift(7),
      PageUp: () => this.shift(0, -1),
      PageDown: () => this.shift(0, 1),
      Enter: () => (day ? this.choose(day.dataset.day) : e.target.click()),
      ' ': () => (day ? this.choose(day.dataset.day) : e.target.click()),
      Escape: () => this.close()
    };
    if (!keys[e.key] || (!day && e.key.startsWith('Arrow'))) return;
    this.keep(e);
    keys[e.key]();
  }
}

class Form {
  static count = 0;
  static messages = { valueMissing: 'Pflichtfeld.', typeMismatch: 'Bitte gültig ausfüllen.', badInput: 'Zahl erwartet.', stepMismatch: 'Ungültiger Wert.', patternMismatch: 'Ungültiges Format.' };
  static inputs = ['text', 'email', 'password', 'number', 'tel', 'url', 'search'];

  constructor(form, { submit, check = null } = {}) {
    this.form = form;
    this.submit = submit;
    this.check = check;
    this.busy = false;
    if (!this.form.id) this.form.id = `form-${++Form.count}`;
    this.form.setAttribute('novalidate', '');
    this.form.setAttribute('autocomplete', 'off');
    this.alert = Dom.el('div', { class: 'alert alert--danger', role: 'alert', hidden: true });
    this.form.prepend(this.alert);
    this.form.addEventListener('submit', (e) => {
      e.preventDefault();
      this.send();
    });
    this.form.addEventListener('keydown', (e) => {
      if (e.key !== 'Enter' || e.isComposing || !(e.target instanceof HTMLInputElement) || e.target.type === 'checkbox') return;
      e.preventDefault();
      this.form.requestSubmit();
    });
  }

  static build(fields, { id = `form-${++Form.count}`, submit = null } = {}) {
    const children = fields.map((spec) => Form.field(spec, id));
    if (fields.some((spec) => spec.required && spec.type !== 'checkbox')) children.push(Dom.el('p', { class: 'field__hint', text: '* Pflichtfeld' }));
    if (submit) children.push(Dom.el('div', { class: 'form-actions' }, [Dom.el('button', { class: 'btn btn--primary', type: 'submit', text: submit })]));
    return Dom.el('form', { id, class: 'stack' }, children);
  }

  static field(spec, formId) {
    const id = `${formId}-${spec.name}`;
    if (spec.type === 'checkbox') {
      return Dom.el('label', { class: 'check' }, [Dom.el('input', { type: 'checkbox', id, name: spec.name, checked: Boolean(spec.value) }), Dom.el('span', { text: spec.label })]);
    }
    const hint = spec.hint ? Dom.el('p', { class: 'field__hint', id: `${id}-hint`, text: spec.hint }) : null;
    const error = Dom.el('p', { class: 'field__error', id: `${id}-error`, hidden: true });
    const control = Form.control(spec, id);
    const target = control.matches('input, textarea') ? control : control.querySelector('input:not([type="hidden"]), button');
    if (target) target.setAttribute('aria-describedby', [hint ? hint.id : '', error.id].filter(Boolean).join(' '));
    const label = Dom.el('label', { class: 'field__label', for: id, text: spec.required ? `${spec.label} *` : spec.label });
    return Dom.el('div', { class: 'field' }, [label, control, hint, error]);
  }

  static control(spec, id) {
    const common = { id, name: spec.name, required: Boolean(spec.required), placeholder: spec.placeholder || null, autocomplete: spec.autocomplete || 'off' };
    if (spec.type === 'textarea') {
      return Dom.el('textarea', { ...common, class: 'textarea', rows: spec.rows || 4, maxlength: spec.max || null, text: spec.value ?? '' });
    }
    if (spec.type === 'select') return new Select(spec, id).element;
    if (spec.type === 'date') return new DatePicker(spec, id).element;
    const type = Form.inputs.includes(spec.type) ? spec.type : 'text';
    const limits = type === 'number' ? { min: spec.min ?? null, max: spec.max ?? null, step: spec.step || 'any', inputmode: 'decimal' } : { minlength: spec.minlength || null, maxlength: spec.max || null };
    return Dom.el('input', { ...common, ...limits, class: 'input', type, value: spec.value ?? null });
  }

  get controls() {
    return Array.from(this.form.elements).filter((control) => control.name && !control.disabled);
  }

  values() {
    const values = {};
    for (const control of this.controls) {
      if (control.type === 'checkbox') values[control.name] = control.checked;
      else if (control.type === 'number') values[control.name] = control.value === '' ? null : Number(control.value);
      else if (control.type === 'password') values[control.name] = control.value;
      else values[control.name] = control.value.trim();
    }
    return values;
  }

  fill(values) {
    for (const control of this.controls) {
      if (!(control.name in values)) continue;
      const value = values[control.name];
      if (control.type === 'checkbox') control.checked = Boolean(value);
      else control.value = value ?? '';
      control.dispatchEvent(new Event('change', { bubbles: true }));
    }
  }

  problem(control) {
    if (control.dataset.invalid) return control.dataset.invalid;
    if (control.type !== 'checkbox' && control.required && control.value.trim() === '') return 'Pflichtfeld.';
    const validity = control.validity;
    if (validity.valid) return null;
    if (validity.tooShort) return `Mindestens ${control.minLength} Zeichen.`;
    if (validity.tooLong) return 'Zu lang.';
    if (validity.rangeUnderflow) return `Mindestens ${Format.number(control.min, String(control.min).includes('.') ? 2 : 0)}.`;
    if (validity.rangeOverflow) return `Höchstens ${Format.number(control.max, String(control.max).includes('.') ? 2 : 0)}.`;
    if (validity.typeMismatch && control.type === 'email') return 'Bitte gültige E-Mail-Adresse.';
    for (const [key, message] of Object.entries(Form.messages)) if (validity[key]) return message;
    return 'Ungültiger Wert.';
  }

  validate() {
    const fields = {};
    for (const control of this.controls) {
      if (control.type === 'hidden' && !control.required && !control.dataset.invalid) continue;
      const message = this.problem(control);
      if (message && !fields[control.name]) fields[control.name] = message;
    }
    if (this.check) Object.assign(fields, this.check(this.values()) || {});
    return fields;
  }

  clear() {
    this.alert.hidden = true;
    this.alert.textContent = '';
    for (const error of this.form.querySelectorAll('.field__error')) {
      error.hidden = true;
      error.textContent = '';
    }
    for (const control of this.form.querySelectorAll('[aria-invalid]')) control.removeAttribute('aria-invalid');
  }

  errors(fields) {
    let first = null;
    const general = [];
    for (const [name, message] of Object.entries(fields)) {
      const control = this.form.querySelector(`[name="${CSS.escape(name)}"]`);
      const wrapper = control ? control.closest('.field') : null;
      const error = wrapper ? wrapper.querySelector('.field__error') : null;
      if (!error) {
        general.push(message);
        continue;
      }
      error.textContent = message;
      error.hidden = false;
      const visible = control.type === 'hidden' ? control.closest('.field').querySelector('button, input:not([type="hidden"])') : control;
      (visible || control).setAttribute('aria-invalid', 'true');
      first = first || visible || control;
    }
    if (general.length) this.message(general.join(' '));
    if (first && typeof first.focus === 'function') first.focus({ preventScroll: true });
  }

  message(text) {
    this.alert.textContent = text;
    this.alert.hidden = false;
  }

  get buttons() {
    return Array.from(document.querySelectorAll(`#${CSS.escape(this.form.id)} [type="submit"], [type="submit"][form="${CSS.escape(this.form.id)}"]`));
  }

  async send() {
    if (this.busy) return;
    this.clear();
    const fields = this.validate();
    if (Object.keys(fields).length) {
      this.errors(fields);
      return;
    }
    this.busy = true;
    for (const button of this.buttons) button.setAttribute('aria-busy', 'true');
    try {
      await this.submit(this.values(), this);
    } catch (error) {
      if (error instanceof ApiError && error.code === 'aborted') return;
      if (error instanceof ApiError && Object.keys(error.fields).length) this.errors(error.fields);
      else this.message(Api.message(error));
    } finally {
      this.busy = false;
      for (const button of this.buttons) button.removeAttribute('aria-busy');
    }
  }
}

class List {
  static delay = 300;

  constructor(container, { load, render, empty = { title: 'Noch nichts vorhanden.', text: '' } }) {
    this.container = container;
    this.load = load;
    this.render = render;
    this.emptyState = empty;
    this.ticket = 0;
    this.items = [];
  }

  async reload() {
    const ticket = ++this.ticket;
    this.container.setAttribute('aria-busy', 'true');
    const timer = setTimeout(() => {
      if (ticket === this.ticket) this.show(this.skeleton());
    }, List.delay);
    try {
      const items = await this.load();
      if (ticket !== this.ticket) return this.items;
      this.items = Array.isArray(items) ? items : [];
      this.show(this.items.length ? this.render(this.items) : this.empty());
    } catch (error) {
      if (ticket !== this.ticket || (error instanceof ApiError && error.code === 'aborted')) return this.items;
      this.show(this.failure(error));
    } finally {
      clearTimeout(timer);
      if (ticket === this.ticket) this.container.removeAttribute('aria-busy');
    }
    return this.items;
  }

  show(node) {
    Dom.clear(this.container).append(node);
  }

  skeleton() {
    return Dom.el('div', { class: 'stack', 'aria-hidden': 'true' }, [1, 2, 3].map(() => Dom.el('div', { class: 'skeleton' })));
  }

  empty() {
    const { title, text, action = null, label = null } = this.emptyState;
    return Dom.el('div', { class: 'empty' }, [
      Dom.el('p', { class: 'empty__title', text: title }),
      text ? Dom.el('p', { text }) : null,
      action ? Dom.el('button', { class: 'btn btn--primary', type: 'button', dataset: { action }, text: label }) : null
    ]);
  }

  failure(error) {
    return UI.failure(error, () => this.reload());
  }
}

class Auth {
  constructor(app, box) {
    this.app = app;
    this.box = box;
    this.account = null;
  }

  static target(path) {
    const valid = typeof path === 'string' && path.startsWith('/') && !path.startsWith('//') && !path.startsWith('/\\') && !path.startsWith('/login');
    return valid ? path : '/';
  }

  static entry() {
    const here = location.pathname + location.search;
    return here === '/' || here.startsWith('/login') ? '/login' : `/login?ziel=${encodeURIComponent(here)}`;
  }

  is(role) {
    return this.account !== null && this.account.role === role;
  }

  async load() {
    try {
      this.account = await this.app.api.get('/auth/me', { key: 'auth-me' });
    } catch (error) {
      this.account = null;
      if (!(error instanceof ApiError) || ![401, 404].includes(error.status)) this.app.ui.fail(error);
    }
    this.render();
  }

  async login(values) {
    this.account = await this.app.api.post('/auth/login', values, { key: 'auth-login' });
    this.render();
  }

  async logout() {
    await this.app.api.post('/auth/logout', {}, { key: 'auth-logout' });
    this.account = null;
    this.render();
    this.app.ui.toast.show('Abgemeldet.', 'success');
    await this.app.router.go('/login', { replace: true });
  }

  expired() {
    if (!this.account) return;
    this.account = null;
    this.render();
    this.app.ui.toast.show('Sitzung abgelaufen. Bitte neu anmelden.', 'warning');
    this.app.router.go(Auth.entry(), { replace: true });
  }

  render() {
    if (!this.box) return;
    const link = this.account ? Dom.el('a', { href: '/konto', dataset: { nav: '' }, text: 'Konto' }) : Dom.el('a', { href: '/login', dataset: { nav: '' }, text: 'Anmelden' });
    Dom.clear(this.box).append(link);
    this.app.router.mark();
  }
}

class UI {
  constructor(app) {
    this.app = app;
    this.modal = new Modal();
    this.toast = new Toast(document.querySelector('[data-role="toast-region"]'));
  }

  bind() {
    document.addEventListener('click', (e) => {
      const copy = Dom.closest(e, '[data-copy]');
      if (copy) {
        Clipboard.copy(copy.dataset.copy).then((done) => this.toast.show(done ? 'Kopiert.' : 'Kopieren nicht möglich.', done ? 'success' : 'warning'));
        return;
      }
      const target = Dom.closest(e);
      if (!target || target.closest('dialog') || target.closest('[data-role="toast-region"]')) return;
      Promise.resolve()
        .then(() => this.app.dispatch(target.dataset.action, target, e))
        .catch((error) => this.fail(error));
    });
  }

  fail(error) {
    if (error instanceof ApiError && error.code === 'aborted') return;
    this.toast.show(Api.message(error), 'danger');
  }

  static failure(error, retry) {
    const button = Dom.el('button', { class: 'btn btn--secondary btn--sm', type: 'button', text: 'Erneut versuchen' });
    button.addEventListener('click', retry);
    return Dom.el('div', { class: 'alert alert--danger', role: 'alert' }, [Dom.el('div', { class: 'stack' }, [Dom.el('p', { text: Api.message(error) }), Dom.el('div', {}, [button])])]);
  }
}

class StartView extends View {
  constructor(app, params) {
    super(app, params);
    this.server = 'wird geprüft';
    this.facts = Dom.el('dl', { class: 'card__body facts' });
    this.unwatch = null;
  }

  get actions() {
    return {
      'demo-toast': () => this.app.ui.toast.show('Gespeichert.', 'success'),
      'demo-server': (target) => this.echo(target),
      'demo-confirm': (target) => this.confirm(target)
    };
  }

  async build() {
    this.renderDevice();
    this.unwatch = Device.onChange(() => this.renderDevice());
    this.checkServer();
    const button = (variant, action, text) => Dom.el('button', { class: `btn btn--${variant}`, type: 'button', dataset: { action }, text });
    return Dom.el('div', { class: 'stack' }, [
      Dom.el('h1', { class: 'page-title', text: `${this.app.name} läuft` }),
      Dom.el('p', { class: 'hint', text: 'Startgerüst. Fühlt sich an wie eine App: kein Zoom, kein Markieren, kein Nachfedern, alles Eigenbau.' }),
      Dom.el('div', { class: 'cluster' }, [
        button('primary', 'demo-confirm', 'Bestätigung anzeigen'),
        button('secondary', 'demo-toast', 'Toast anzeigen'),
        button('secondary', 'demo-server', 'Server testen'),
        button('ghost', 'theme-toggle', 'Farbschema wechseln')
      ]),
      Dom.el('section', { class: 'card', 'aria-labelledby': 'device-title' }, [
        Dom.el('div', { class: 'card__header' }, [Dom.el('h2', { class: 'section-title', id: 'device-title', text: 'Erkanntes Gerät' })]),
        this.facts
      ])
    ]);
  }

  leave() {
    if (this.unwatch) this.unwatch();
  }

  async checkServer() {
    try {
      await this.app.api.get('/health', { key: 'health', timeout: 5000 });
      this.server = 'erreichbar';
    } catch (error) {
      this.server = error instanceof ApiError && error.status === 404 ? 'keiner, nur statische Dateien' : 'nicht erreichbar';
    }
    this.renderDevice();
  }

  async echo(target) {
    if (this.app.ui.modal.isOpen) return;
    const text = await this.app.ui.modal.prompt({ title: 'Server testen', label: 'Text an den Server', validate: (value) => (value.trim() ? null : 'Bitte etwas eingeben.') });
    if (text === null) return;
    target.setAttribute('aria-busy', 'true');
    try {
      const data = await this.app.api.post('/echo', { text }, { key: 'demo-server' });
      if (typeof data?.text !== 'string') throw new ApiError(0, 'format', Api.fallback);
      this.app.ui.toast.show(`Server antwortet: ${data.text}`, 'success');
    } finally {
      target.removeAttribute('aria-busy');
    }
  }

  async confirm(target) {
    if (this.app.ui.modal.isOpen) return;
    target.setAttribute('aria-busy', 'true');
    const ok = await this.app.ui.modal.confirm({ title: 'Eintrag löschen?', text: 'Diese Aktion kann nicht rückgängig gemacht werden.', ok: 'Löschen', danger: true });
    target.removeAttribute('aria-busy');
    this.app.ui.toast.show(ok ? 'Gelöscht.' : 'Abgebrochen.', ok ? 'success' : 'info');
  }

  renderDevice() {
    const list = this.facts;
    const info = Device.info;
    const rows = [
      ['Betriebssystem', info.osName],
      ['Browser', info.version ? `${info.browserName} ${info.version}` : info.browserName],
      ['Engine', info.engineName],
      ['Gerät', info.formName],
      ['Eingabe', info.input === 'touch' ? 'Touch' : 'Maus oder Trackpad'],
      ['Installiert', info.standalone ? 'ja, ohne Browserleiste' : 'nein, im Browser'],
      ['In-App-Browser', info.inApp ? 'ja' : 'nein'],
      ['Leistung', info.lowPower ? 'schwach oder Datensparmodus' : 'normal'],
      ['Pixeldichte', `${info.dpr}x`],
      ['Fehlende Funktionen', Compat.missing.join(', ') || 'keine'],
      ['Server', this.server],
      ['Modus', Env.development ? 'Entwicklung: Neu laden (Shift+Cmd+R) und Entwicklerwerkzeuge (Cmd+Option+I/J/C, F12) frei' : 'Produktion: alle Tasten gesperrt'],
      ['Kennung', Device.ua]
    ];
    Dom.clear(list);
    for (const [label, value] of rows) list.append(Dom.el('dt', { text: label }), Dom.el('dd', { text: value, 'data-selectable': label === 'Kennung' }));
  }
}

class NotFoundView extends View {
  get title() {
    return 'Nicht gefunden';
  }

  async build() {
    return Dom.el('div', { class: 'empty' }, [
      Dom.el('p', { class: 'empty__title', text: 'Seite nicht gefunden' }),
      Dom.el('p', { text: 'Diese Adresse gibt es nicht.' }),
      Dom.el('a', { class: 'btn btn--primary', href: '/', text: 'Zur Startseite' })
    ]);
  }
}

class LoginView extends View {
  get title() {
    return 'Anmelden';
  }

  async build() {
    const target = Auth.target(this.params.ziel);
    if (this.app.auth.account) {
      this.app.router.go(target, { replace: true });
      return Dom.el('div');
    }
    const form = Form.build([
      { name: 'email', label: 'E-Mail', type: 'email', required: true, max: 254, autocomplete: 'username' },
      { name: 'password', label: 'Passwort', type: 'password', required: true, max: 200, autocomplete: 'current-password' }
    ], { submit: 'Anmelden' });
    new Form(form, {
      submit: async (values) => {
        await this.app.auth.login(values);
        await this.app.router.go(target, { replace: true });
      }
    });
    return Dom.el('div', { class: 'stack narrow' }, [Dom.el('h1', { class: 'page-title', text: 'Anmelden' }), form]);
  }
}

class AccountView extends View {
  get title() {
    return 'Konto';
  }

  get actions() {
    return { logout: () => this.app.auth.logout() };
  }

  async build() {
    const account = this.app.auth.account;
    const rows = [['Name', account.name], ['E-Mail', account.email], ['Rolle', account.role === 'admin' ? 'Admin' : 'Nutzer'], ['Mandant', account.tenant.name]];
    const form = Form.build([
      { name: 'current', label: 'Aktuelles Passwort', type: 'password', required: true, max: 200, autocomplete: 'current-password' },
      { name: 'password', label: 'Neues Passwort', type: 'password', required: true, minlength: 10, max: 200, autocomplete: 'new-password', hint: 'Mindestens 10 Zeichen.' },
      { name: 'repeat', label: 'Neues Passwort wiederholen', type: 'password', required: true, max: 200, autocomplete: 'new-password' }
    ], { submit: 'Passwort ändern' });
    new Form(form, {
      check: (values) => (values.repeat && values.repeat !== values.password ? { repeat: 'Stimmt nicht überein.' } : null),
      submit: async ({ current, password }, sender) => {
        await this.app.api.post('/auth/password', { current, password }, { key: 'auth-password' });
        sender.form.reset();
        this.app.ui.toast.show('Passwort geändert. Andere Geräte sind abgemeldet.', 'success');
      }
    });
    const links = [Dom.el('button', { class: 'btn btn--secondary', type: 'button', dataset: { action: 'logout' }, text: 'Abmelden' })];
    if (this.app.auth.is('admin')) links.unshift(Dom.el('a', { class: 'btn btn--secondary', href: '/benutzer', text: 'Benutzer verwalten' }));
    return Dom.el('div', { class: 'stack narrow' }, [
      Dom.el('h1', { class: 'page-title', text: 'Konto' }),
      Dom.el('dl', { class: 'card card__body facts' }, rows.flatMap(([label, value]) => [Dom.el('dt', { text: label }), Dom.el('dd', { text: value })])),
      Dom.el('div', { class: 'cluster' }, links),
      Dom.el('h2', { class: 'section-title', text: 'Passwort ändern' }),
      form
    ]);
  }
}

class UsersView extends View {
  get title() {
    return 'Benutzer';
  }

  get actions() {
    return { 'user-toggle': (target) => this.toggle(target) };
  }

  async build() {
    const box = Dom.el('div');
    this.list = new List(box, {
      load: () => this.app.api.get('/users', { key: 'users' }),
      render: (users) => Dom.el('ul', { class: 'stack' }, users.map((user) => this.row(user))),
      empty: { title: 'Noch keine Benutzer.' }
    });
    const form = Form.build([
      { name: 'name', label: 'Name', required: true, max: 120 },
      { name: 'email', label: 'E-Mail', type: 'email', required: true, max: 254 },
      { name: 'password', label: 'Startpasswort', type: 'password', required: true, minlength: 10, max: 200, autocomplete: 'new-password', hint: 'Mindestens 10 Zeichen.' },
      { name: 'admin', label: 'Admin-Rechte', type: 'checkbox' }
    ], { submit: 'Benutzer anlegen' });
    new Form(form, {
      submit: async ({ admin, ...values }, sender) => {
        await this.app.api.post('/users', { ...values, role: admin ? 'admin' : 'user' }, { key: 'user-create' });
        sender.form.reset();
        this.app.ui.toast.show('Benutzer angelegt.', 'success');
        await this.list.reload();
      }
    });
    this.list.reload();
    return Dom.el('div', { class: 'stack narrow' }, [Dom.el('h1', { class: 'page-title', text: 'Benutzer' }), box, Dom.el('h2', { class: 'section-title', text: 'Neuer Benutzer' }), form]);
  }

  row(user) {
    const state = user.active ? (user.role === 'admin' ? ['info', 'Admin'] : ['success', 'Aktiv']) : ['neutral', 'Gesperrt'];
    const toggle = user.id === this.app.auth.account.id ? null : Dom.el('button', { class: 'btn btn--ghost btn--sm', type: 'button', dataset: { action: 'user-toggle', id: String(user.id), active: String(user.active) }, text: user.active ? 'Sperren' : 'Entsperren' });
    return Dom.el('li', { class: 'card card__body cluster' }, [
      Dom.el('div', { class: 'stack' }, [Dom.el('strong', { text: user.name }), Dom.el('span', { class: 'hint', text: user.email })]),
      Dom.el('span', { class: `badge badge--${state[0]}`, text: state[1] }),
      toggle
    ]);
  }

  async toggle(target) {
    if (this.app.ui.modal.isOpen) return;
    const active = target.dataset.active !== 'true';
    if (!active && !(await this.app.ui.modal.confirm({ title: 'Benutzer sperren?', text: 'Der Benutzer wird sofort abgemeldet.', ok: 'Sperren', danger: true }))) return;
    target.setAttribute('aria-busy', 'true');
    try {
      await this.app.api.patch(`/users/${target.dataset.id}`, { active }, { key: `user-${target.dataset.id}` });
      this.app.ui.toast.show(active ? 'Benutzer entsperrt.' : 'Benutzer gesperrt.', 'success');
      await this.list.reload();
    } finally {
      target.removeAttribute('aria-busy');
    }
  }
}

class Table {
  static build({ columns, rows, sort = '', order = 'asc', label = '', onSort = null, onRow = null }) {
    const head = Dom.el('tr', {}, columns.map((column) => Table.header(column, sort, order, Boolean(onSort))));
    const body = Dom.el('tbody', {}, rows.map((row, index) => Dom.el('tr', { tabindex: onRow ? '0' : null, dataset: { index: String(index) } }, columns.map((column) => Dom.el('td', { text: column.format ? column.format(row[column.key], row) : String(row[column.key] ?? '–') })))));
    const table = Dom.el('table', { class: onRow ? 'table table--rows' : 'table', 'aria-label': label || null }, [Dom.el('thead', {}, [head]), body]);
    table.addEventListener('click', (e) => {
      const sorter = e.target.closest('[data-sort]');
      if (sorter && onSort) onSort(sorter.dataset.sort, sorter.dataset.sort === sort && order === 'asc' ? 'desc' : 'asc');
      const line = e.target.closest('tbody tr');
      if (line && onRow) onRow(rows[Number(line.dataset.index)]);
    });
    table.addEventListener('keydown', (e) => {
      const line = e.target.closest('tbody tr');
      if (e.key !== 'Enter' || !line || !onRow) return;
      e.preventDefault();
      onRow(rows[Number(line.dataset.index)]);
    });
    return Dom.el('div', { class: 'scroll-x' }, [table]);
  }

  static header(column, sort, order, sortable) {
    const active = column.key === sort;
    const state = active ? (order === 'desc' ? 'descending' : 'ascending') : null;
    const content = sortable ? Dom.el('button', { class: 'table__sort', type: 'button', dataset: { sort: column.key }, text: column.label }) : column.label;
    return Dom.el('th', { scope: 'col', 'aria-sort': state }, [content]);
  }
}

class ResourceView extends View {
  static types = { text: 'text', textarea: 'textarea', email: 'email', int: 'number', number: 'number', bool: 'checkbox', date: 'date', select: 'select' };
  static limit = 50;
  static wait = 300;

  constructor(app, params) {
    super(app, params);
    this.meta = null;
    this.query = { q: '', sort: '', order: 'asc', offset: 0 };
    this.total = 0;
    this.timer = 0;
  }

  get title() {
    return this.meta ? this.meta.plural : '';
  }

  get actions() {
    return {
      'resource-new': () => this.edit(null),
      'resource-page': (target) => this.page(Number(target.dataset.step))
    };
  }

  static display(field, value) {
    if (value === null || value === undefined || value === '') return '–';
    if (field.type === 'bool') return value ? 'Ja' : 'Nein';
    if (field.type === 'date') return Format.date(value);
    if (field.type === 'int') return Format.number(value);
    if (field.type === 'number') return Format.number(value, Number.isInteger(value) ? 0 : 2);
    if (field.type === 'select') return (field.options.find((option) => option.value === value) || { label: String(value) }).label;
    return String(value);
  }

  static spec(field) {
    return { name: field.name, label: field.label, type: ResourceView.types[field.type], required: field.required, min: field.min, max: field.max, step: field.type === 'int' ? 1 : null, options: field.options };
  }

  async build() {
    this.meta = await this.app.resource(this.params.resource);
    this.columns = this.meta.fields.filter((field) => field.type !== 'textarea');
    const box = Dom.el('div');
    this.pager = Dom.el('div', { class: 'cluster', hidden: true });
    this.list = new List(box, { load: () => this.load(), render: (items) => this.table(items) });
    const search = Dom.el('input', { class: 'input', type: 'search', name: 'q', placeholder: 'Suchen …', 'aria-label': `${this.meta.plural} durchsuchen` });
    search.addEventListener('input', () => this.search(search.value));
    this.list.reload();
    return Dom.el('div', { class: 'stack' }, [
      Dom.el('div', { class: 'cluster cluster--between' }, [
        Dom.el('h1', { class: 'page-title', text: this.meta.plural }),
        Dom.el('button', { class: 'btn btn--primary', type: 'button', dataset: { action: 'resource-new' }, text: `${this.meta.label} anlegen` })
      ]),
      search,
      box,
      this.pager
    ]);
  }

  leave() {
    clearTimeout(this.timer);
  }

  search(text) {
    clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.query = { ...this.query, q: text.trim(), offset: 0 };
      this.list.reload();
    }, ResourceView.wait);
  }

  sort(key, order) {
    this.query = { ...this.query, sort: key, order, offset: 0 };
    this.list.reload();
  }

  page(step) {
    this.query = { ...this.query, offset: Math.max(0, this.query.offset + step * ResourceView.limit) };
    this.list.reload();
  }

  async load() {
    const params = new URLSearchParams({ limit: String(ResourceView.limit), offset: String(this.query.offset) });
    if (this.query.q) params.set('q', this.query.q);
    if (this.query.sort) {
      params.set('sort', this.query.sort);
      params.set('order', this.query.order);
    }
    const data = await this.app.api.get(`/${this.meta.name}?${params}`, { key: `resource-${this.meta.name}` });
    if (!data.items.length && this.query.offset > 0) {
      this.query = { ...this.query, offset: Math.max(0, this.query.offset - ResourceView.limit) };
      return this.load();
    }
    this.total = data.total;
    this.list.emptyState = this.query.q ? { title: 'Keine Treffer.', text: 'Andere Suche versuchen.' } : { title: `Noch keine ${this.meta.plural}.`, text: '', action: 'resource-new', label: `${this.meta.label} anlegen` };
    this.paging(data.items.length);
    return data.items;
  }

  paging(count) {
    const { offset } = this.query;
    this.pager.hidden = this.total <= ResourceView.limit;
    if (this.pager.hidden) return;
    const button = (step, text, disabled) => Dom.el('button', { class: 'btn btn--secondary btn--sm', type: 'button', dataset: { action: 'resource-page', step: String(step) }, disabled, text });
    Dom.clear(this.pager).append(
      button(-1, 'Zurück', offset === 0),
      Dom.el('span', { class: 'hint', text: `${Format.number(offset + 1)}–${Format.number(offset + count)} von ${Format.number(this.total)}` }),
      button(1, 'Weiter', offset + count >= this.total)
    );
  }

  table(items) {
    return Table.build({
      columns: this.columns.map((field) => ({ key: field.name, label: field.label, format: (value) => ResourceView.display(field, value) })),
      rows: items,
      sort: this.query.sort,
      order: this.query.order,
      label: this.meta.plural,
      onSort: (key, order) => this.sort(key, order),
      onRow: (item) => this.edit(item)
    });
  }

  async edit(item) {
    if (this.app.ui.modal.isOpen) return;
    const path = `/${this.meta.name}`;
    const options = { key: `resource-${this.meta.name}-save` };
    const result = await this.app.ui.modal.form({
      title: item ? `${this.meta.label} bearbeiten` : `${this.meta.label} anlegen`,
      fields: this.meta.fields.map((field) => ResourceView.spec(field)),
      values: item,
      ok: item ? 'Speichern' : 'Anlegen',
      submit: (values) => (item ? this.app.api.patch(`${path}/${item.id}`, values, options) : this.app.api.post(path, values, options)),
      remove: item ? () => this.app.api.delete(`${path}/${item.id}`, options) : null
    });
    if (result === null) return;
    this.app.ui.toast.show(result === Modal.removed ? 'Gelöscht.' : 'Gespeichert.', 'success');
    await this.list.reload();
  }
}

class App {
  constructor() {
    Device.init();
    Compat.init();
    this.lock = new BrowserLock();
    this.store = new Store('app');
    this.theme = new Theme(this.store);
    this.api = new Api();
    this.connection = new Connection(document.querySelector('[data-role="offline"]'));
    this.ui = new UI(this);
    this.auth = new Auth(this, document.querySelector('[data-role="account"]'));
    this.schema = null;
    this.api.onUnauthorized = () => this.auth.expired();
    this.router = new Router(this, document.querySelector('[data-role="page"]'));
    this.routes();
  }

  get name() {
    return this.router.base;
  }

  routes() {
    this.router
      .add('/', StartView)
      .add('/login', LoginView)
      .add('/konto', AccountView, { auth: true })
      .add('/benutzer', UsersView, { auth: true, role: 'admin' })
      .missing(NotFoundView);
  }

  get actions() {
    return { 'theme-toggle': () => this.theme.toggle() };
  }

  async resource(name) {
    if (!this.schema) {
      this.schema = this.api.get('/schema', { key: 'schema' }).catch((error) => {
        this.schema = null;
        throw error;
      });
    }
    const { resources } = await this.schema;
    const found = resources.find((resource) => resource.name === name);
    if (!found) throw new ApiError(404, 'not_found', 'Diese Liste gibt es nicht.');
    return found;
  }

  async dispatch(name, target, event) {
    const view = this.router.view;
    const handler = (view && view.actions[name]) || this.actions[name];
    if (!handler) {
      this.ui.toast.show(`Unbekannte Aktion: ${name}`, 'warning');
      return;
    }
    await handler(target, event);
  }

  async start() {
    if (!Compat.supported) {
      Compat.showUnsupported();
      return;
    }
    this.ui.bind();
    await this.auth.load();
    await this.router.start();
  }
}

new App().start();
