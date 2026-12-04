class Dom {
  static blockedAttrs = /^(on.*|style|title)$/i;
  static urlAttrs = /^(href|src|action|formaction)$/i;
  static safeUrl = /^(https?:|mailto:|tel:|\/|\.\/|\.\.\/|#|\?|[^:]*$)/i;
  static fieldDefaults = { autocomplete: 'off', autocorrect: 'off', autocapitalize: 'off' };
  static defaults = { input: Dom.fieldDefaults, textarea: Dom.fieldDefaults };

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
    return {
      os,
      browser: browser.name,
      version: browser.version,
      engine: Device.engine(ua, os, browser.name),
      form: Device.form(ua, os),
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
      orientation: width >= height ? 'landscape' : 'portrait',
      size: Device.size(width)
    };
  }

  static hardware() {
    return {
      cores: typeof navigator.hardwareConcurrency === 'number' ? navigator.hardwareConcurrency : null,
      memory: typeof navigator.deviceMemory === 'number' ? navigator.deviceMemory : null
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
    const screen = Device.screen();
    return {
      ...base,
      input: Media.matches('(pointer: coarse)') ? 'touch' : 'mouse',
      hover: Media.matches('(hover: hover)'),
      standalone: Media.matches('(display-mode: standalone)') || navigator.standalone === true,
      lowPower: Device.lowPower,
      screen,
      tier: Device.tier(base, Device.hardware())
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
    ['setRangeText', () => typeof HTMLTextAreaElement.prototype.setRangeText === 'function']
  ];
  static backKeys = new Set(['GoBack', 'BrowserBack', 'XF86Back']);
  static backCodes = new Set([461, 10009]);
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

  static get storage() {
    try {
      return window.sessionStorage;
    } catch {
      return null;
    }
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

  static showUnsupported() {
    const target = document.querySelector('main') || document.body;
    Dom.clear(target);
    target.append(Dom.el('div', { class: 'empty', role: 'alert' }, [
      Dom.el('p', { class: 'empty__title', text: 'This browser is not supported' }),
      Dom.el('p', { text: 'Update your browser, or open the playground in a current Safari, Chrome, Edge or Firefox.' })
    ]));
  }
}

class BackGesture {
  static stack = [];
  static armed = false;
  static leaving = false;
  static bound = false;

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
    if (!BackGesture.armed) return;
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
  static editKeys = new Set(['Backspace', 'Delete', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown', 'Shift', 'CapsLock', 'Meta', 'Control', 'AltGraph', 'Dead', 'Process', 'Unidentified']);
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
}

class Store {
  constructor(prefix, area) {
    this.prefix = prefix;
    this.area = area;
  }

  key(name) {
    return `${this.prefix}:${name}`;
  }

  get(name, fallback = null) {
    try {
      const raw = this.area.getItem(this.key(name));
      return raw === null ? fallback : JSON.parse(raw);
    } catch {
      return fallback;
    }
  }

  set(name, value) {
    try {
      this.area.setItem(this.key(name), JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  }

  remove(name) {
    try {
      this.area.removeItem(this.key(name));
      return true;
    } catch {
      return false;
    }
  }
}

class ApiError extends Error {
  constructor(status, code, message) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

class Api {
  static timeout = 45000;
  static retryDelay = 800;
  static maxBody = 1024 * 1024;
  static encoder = new TextEncoder();
  static fallback = 'That did not work. Please try again.';

  constructor(base) {
    this.base = base;
    this.bearer = '';
    this.pending = new Map();
    this.latest = new Map();
  }

  get(path, options) {
    return this.request('GET', path, undefined, options);
  }

  post(path, body, options) {
    return this.request('POST', path, body, options);
  }

  static retryable(error) {
    return error.code === 'network' || error.code === 'timeout' || [502, 504].includes(error.status);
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
          if (key && this.latest.get(key) !== ticket) throw new ApiError(0, 'aborted', 'Cancelled.');
        }
      }
    } finally {
      if (key && this.latest.get(key) === ticket) this.latest.delete(key);
    }
  }

  static payload(body) {
    if (body === undefined) return undefined;
    const text = JSON.stringify(body);
    if (text.length * 3 > Api.maxBody && Api.encoder.encode(text).length > Api.maxBody) throw new ApiError(413, 'too_large', 'The file is too large: the playground takes 1 MiB at most.');
    return text;
  }

  async send(method, path, body, key, timeout) {
    if (!navigator.onLine) throw new ApiError(0, 'offline', 'No connection.');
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
    if (this.bearer) headers.Authorization = `Bearer ${this.bearer}`;
    try {
      const response = await fetch(`${this.base}${path}`, {
        method,
        headers,
        body: payload,
        credentials: 'omit',
        cache: 'no-store',
        signal: controller.signal
      });
      const data = await this.parse(response);
      if (controller.signal.aborted) throw controller.signal.reason === 'timeout' ? new ApiError(0, 'timeout', 'The playground does not answer. Please try again.') : new ApiError(0, 'aborted', 'Cancelled.');
      if (!response.ok) throw this.failure(response.status, data);
      return data;
    } catch (error) {
      if (error instanceof ApiError) throw error;
      if (controller.signal.reason === 'timeout') throw new ApiError(0, 'timeout', 'The playground does not answer. Please try again.');
      if (controller.signal.aborted) throw new ApiError(0, 'aborted', 'Cancelled.');
      throw new ApiError(0, 'network', 'The playground cannot be reached. Check the connection.');
    } finally {
      clearTimeout(timer);
      if (key && this.pending.get(key) === controller) this.pending.delete(key);
    }
  }

  async parse(response) {
    if (!(response.headers.get('content-type') || '').includes('application/json')) return null;
    try {
      return await response.json();
    } catch {
      return null;
    }
  }

  failure(status, data) {
    const error = data && typeof data.error === 'object' && data.error ? data.error : {};
    const message = typeof error.message === 'string' && error.message ? error.message : Api.fallback;
    return new ApiError(status, typeof error.kind === 'string' ? error.kind : 'http', message);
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
    return Dom.el('button', { class: className, type: 'button', 'aria-label': 'Close', dataset: { action }, text: '×' });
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

  actions({ ok, cancel, danger }) {
    return {
      cancelBtn: Dom.el('button', { class: 'btn btn--secondary', type: 'button', dataset: { action: 'modal-close' }, text: cancel }),
      okBtn: Dom.el('button', { class: `btn ${danger ? 'btn--danger' : 'btn--primary'}`, type: 'button', dataset: { action: 'modal-ok' }, text: ok })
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
    const target = focus || dialog.querySelector('[data-action="modal-ok"]');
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

  confirm({ title, text, ok = 'Confirm', cancel = 'Cancel', danger = false }) {
    return new Promise((resolve) => {
      let settled = false;
      const finish = (value) => {
        if (settled) return;
        settled = true;
        this.pending = null;
        resolve(value);
        this.close();
      };
      const { cancelBtn, okBtn } = this.actions({ ok, cancel, danger });
      const dialog = this.open({
        title,
        size: 'sm',
        body: [Dom.el('p', { text })],
        actions: [cancelBtn, okBtn],
        focus: danger ? cancelBtn : okBtn,
        onCancel: () => finish(false),
        onOk: () => finish(true)
      });
      if (!dialog) {
        finish(false);
        return;
      }
      this.pending = () => finish(false);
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

class UI {
  constructor(app) {
    this.app = app;
    this.modal = new Modal();
    this.toast = new Toast(document.querySelector('[data-role="toast-region"]'));
  }

  bind() {
    document.addEventListener('click', (e) => {
      const target = Dom.closest(e);
      if (!target || target.closest('dialog') || target.closest('[data-role="toast-region"]')) return;
      this.app.dispatch(target.dataset.action, target);
    });
  }

  fail(error) {
    if (error instanceof ApiError && error.code === 'aborted') return;
    this.toast.show(Api.message(error), 'danger');
  }
}

class Session {
  constructor(app) {
    this.app = app;
    this.preview = '';
    this.file = '';
    this.idle = 0;
  }

  get open() {
    return this.app.api.bearer !== '';
  }

  take(data) {
    if (!data || typeof data.session !== 'string' || typeof data.preview !== 'string' || typeof data.file !== 'string') throw new ApiError(0, 'format', Api.fallback);
    this.app.api.bearer = data.session;
    this.preview = data.preview;
    this.file = data.file;
    this.idle = Number(data.idle_seconds) || 0;
    this.app.store.set('session', { session: data.session, preview: data.preview, file: data.file, idle_seconds: this.idle });
  }

  resume() {
    try {
      this.take(this.app.store.get('session'));
      return true;
    } catch {
      return false;
    }
  }

  forget() {
    this.app.api.bearer = '';
    this.app.store.remove('session');
  }

  async begin() {
    this.forget();
    this.take(await this.app.api.post('playground/session', undefined, { key: 'session' }));
  }

  async reset() {
    if (this.open) {
      try {
        this.take(await this.app.api.post('playground/reset', undefined, { key: 'session' }));
        return;
      } catch (error) {
        if (!Session.ended(error)) throw error;
      }
    }
    await this.begin();
  }

  static ended(error) {
    return error instanceof ApiError && error.status === 401;
  }

  async read() {
    const file = await this.app.api.get(`api/read?file=${encodeURIComponent(this.file)}`, { key: 'read' });
    if (!file || typeof file.content !== 'string' || file.encoding !== 'utf-8') throw new ApiError(0, 'format', Api.fallback);
    return file.content;
  }

  write(content) {
    return this.app.api.post('api/write', { file: this.file, content }, { key: 'write' });
  }

  describe() {
    return this.app.api.post('api/describe', { page: '/' }, { key: 'describe' });
  }
}

class Editor {
  static indent = '    ';

  constructor(app, field) {
    this.app = app;
    this.field = field;
    this.saved = '';
    this.field.addEventListener('keydown', (e) => this.key(e));
    this.field.addEventListener('input', () => this.app.changed());
  }

  get text() {
    return this.field.value;
  }

  get dirty() {
    return this.field.value !== this.saved;
  }

  load(text) {
    this.saved = text;
    this.field.value = text;
    this.field.readOnly = false;
  }

  kept(text) {
    this.saved = text;
  }

  key(e) {
    const command = (e.metaKey || e.ctrlKey) && !e.altKey;
    if (command && (e.key || '').toLowerCase() === 's') {
      e.preventDefault();
      this.app.dispatch('save', null);
      return;
    }
    if (e.key !== 'Tab' || command || e.altKey || e.shiftKey || this.field.readOnly) return;
    e.preventDefault();
    this.field.setRangeText(Editor.indent, this.field.selectionStart, this.field.selectionEnd, 'end');
    this.app.changed();
  }
}

class Preview {
  static states = { diagnostic: 'Does not compile', unsupported: 'Not supported yet', compiler: 'The compiler failed', runtime: 'Cannot run' };

  constructor(frame, panel) {
    this.frame = frame;
    this.panel = panel;
  }

  show(address) {
    this.panel.hidden = true;
    this.panel.textContent = '';
    this.frame.hidden = false;
    this.frame.src = address;
  }

  report(text) {
    this.frame.hidden = true;
    this.frame.removeAttribute('src');
    this.panel.textContent = text;
    Animate.show(this.panel, { duration: '--dur-fast' });
  }

  static state(page) {
    return Preview.states[page.state] || 'Cannot run';
  }
}

class App {
  constructor() {
    Device.init();
    Compat.init();
    this.lock = new BrowserLock();
    this.store = new Store('rusterpret-playground', Compat.storage);
    this.api = new Api('.rusterpret/');
    this.connection = new Connection(document.querySelector('[data-role="offline"]'));
    this.ui = new UI(this);
    this.session = new Session(this);
    this.editor = new Editor(this, document.querySelector('[data-role="source"]'));
    this.preview = new Preview(document.querySelector('[data-role="preview"]'), document.querySelector('[data-role="diagnostic"]'));
    this.state = document.querySelector('[data-role="state"]');
    this.buttons = { save: document.querySelector('[data-action="save"]'), reset: document.querySelector('[data-action="reset"]') };
    this.busy = false;
  }

  get actions() {
    return { save: () => this.save(), reset: () => this.reset() };
  }

  async dispatch(name, target) {
    const handler = this.actions[name];
    if (!handler || this.busy) return;
    if (target && target.getAttribute('aria-disabled') === 'true') return;
    this.work(true);
    try {
      await handler();
    } catch (error) {
      this.say('Something went wrong');
      this.ui.fail(error);
    } finally {
      this.work(false);
    }
  }

  say(text) {
    if (this.state.textContent !== text) this.state.textContent = text;
  }

  enable(name, on) {
    const button = this.buttons[name];
    if ((button.getAttribute('aria-disabled') === 'true') === !on) return;
    if (on) button.removeAttribute('aria-disabled');
    else button.setAttribute('aria-disabled', 'true');
  }

  work(on) {
    this.busy = on;
    for (const button of Object.values(this.buttons)) {
      if (on) button.setAttribute('aria-busy', 'true');
      else button.removeAttribute('aria-busy');
    }
    if (!on) this.changed();
  }

  changed() {
    this.enable('save', this.editor.dirty && !this.busy);
    if (this.editor.dirty && !this.busy) this.say('Not saved');
  }

  async look(done) {
    const page = await this.session.describe();
    if (page && page.state === 'ready') {
      this.preview.show(this.session.preview);
      this.say(done);
      return;
    }
    this.preview.report(page && typeof page.report === 'string' ? page.report : 'This page cannot run.');
    this.say(Preview.state(page || {}));
  }

  async load(done) {
    this.editor.load(await this.session.read());
    this.enable('reset', true);
    await this.look(done);
  }

  async save() {
    if (!this.editor.dirty) return;
    this.say('Saving …');
    const text = this.editor.text;
    try {
      await this.session.write(text);
    } catch (error) {
      if (!Session.ended(error)) throw error;
      await this.session.begin();
      await this.session.write(text);
      this.ui.toast.show('The session had ended because it was not used for a while. A new one runs your code, and what the page had stored is gone.', 'warning');
    }
    this.editor.kept(text);
    await this.look('Saved');
  }

  async reset() {
    if (this.session.open) {
      if (this.ui.modal.isOpen) return;
      const ok = await this.ui.modal.confirm({ title: 'Reset the session?', text: 'Your changes to index.rs and everything the page has stored are discarded. The playground starts again with the example.', ok: 'Reset', danger: true });
      if (!ok) return;
    }
    this.say('Starting a session …');
    await this.session.reset();
    await this.load('Ready');
  }

  async begin() {
    if (this.session.resume()) {
      try {
        await this.load('Ready');
        return;
      } catch (error) {
        if (!Session.ended(error)) throw error;
      }
    }
    await this.session.begin();
    await this.load('Ready');
  }

  async start() {
    if (!Compat.supported || !Compat.storage) {
      Compat.showUnsupported();
      return;
    }
    this.ui.bind();
    this.work(true);
    try {
      await this.begin();
    } catch (error) {
      this.say('No session');
      this.enable('reset', true);
      this.ui.fail(error);
    } finally {
      this.work(false);
    }
  }
}

new App().start();
