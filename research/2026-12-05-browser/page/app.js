class Dom {
  static blockedAttrs = /^(on.*|style|title)$/i;
  static urlAttrs = /^(href|src|action|formaction)$/i;
  static safeUrl = /^(https?:|mailto:|tel:|\/|\.\/|\.\.\/|#|\?|[^:]*$)/i;

  static el(tag, attrs = {}, children = []) {
    const node = document.createElement(tag);
    for (const [key, value] of Object.entries(attrs)) {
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
  static osNames = { ios: 'iOS', ipados: 'iPadOS', android: 'Android', tizen: 'Tizen', webos: 'webOS', macos: 'macOS', windows: 'Windows', chromeos: 'ChromeOS', linux: 'Linux', unknown: 'unknown' };
  static browserNames = { safari: 'Safari', chrome: 'Chrome', edge: 'Edge', firefox: 'Firefox', samsung: 'Samsung Internet', opera: 'Opera', uc: 'UC Browser', yandex: 'Yandex', huawei: 'Huawei Browser', miui: 'Mi Browser', unknown: 'unknown' };
  static engineNames = { webkit: 'WebKit', blink: 'Blink', gecko: 'Gecko', unknown: 'unknown' };
  static formNames = { phone: 'phone', tablet: 'tablet', desktop: 'desktop', tv: 'TV' };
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

  static get described() {
    const info = Device.info;
    const cores = info.hardware.cores === null ? 'an unknown number of' : String(info.hardware.cores);
    return `${info.browserName} ${info.version} on ${info.osName}, ${info.engineName}, ${info.formName}, ${cores} logical processors, ${info.screen.width} × ${info.screen.height} CSS pixels at ${info.dpr}×`;
  }

  static get agent() {
    return Device.ua;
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
    ['WebAssembly', () => typeof WebAssembly === 'object' && typeof WebAssembly.instantiate === 'function'],
    ['PointerEvent', () => typeof PointerEvent === 'function']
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
    const target = document.querySelector('[data-role="page"]') || document.body;
    Dom.clear(target);
    target.append(Dom.el('div', { class: 'empty', role: 'alert' }, [
      Dom.el('p', { class: 'empty__title', text: 'This browser cannot show the page' }),
      Dom.el('p', { text: `It lacks: ${Compat.missing.join(', ')}. Open the page in a current Chrome, Edge, Firefox or Safari.` })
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

class ApiError extends Error {
  constructor(status, code, message) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

class Api {
  static retryDelay = 800;

  asset(path) {
    return fetch(path, { credentials: 'same-origin', cache: 'no-store' });
  }

  async bytes(path) {
    if (!navigator.onLine) throw new ApiError(0, 'offline', 'There is no connection to the server.');
    for (let attempt = 1; ; attempt += 1) {
      try {
        const response = await this.asset(path);
        return { status: response.status, headers: response.headers, bytes: new Uint8Array(await response.arrayBuffer()) };
      } catch {
        if (attempt >= 2) throw new ApiError(0, 'network', `The server did not deliver ${path}.`);
        await new Promise((resolve) => setTimeout(resolve, Api.retryDelay));
      }
    }
  }
}

class Layer {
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

  open({ title, body = [], actions = [], size = 'md', onOk = null }) {
    this.closeNow();
    this.opener = document.activeElement;
    const dialog = this.build({ title, body, actions, size });
    const cancel = () => this.close();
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
    const target = dialog.querySelector('[data-action="modal-ok"]');
    if (target instanceof HTMLElement) target.focus({ preventScroll: true });
    return dialog;
  }

  closeNow() {
    const dialog = this.dialog;
    if (!dialog) return;
    this.dialog = null;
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
}

class Vm {
  static BEGIN = 0;
  static FEED = 1;
  static LOAD = 2;
  static START = 3;
  static NUMBER = 4;
  static TEXT = 5;
  static CALL = 6;
  static ONCE = 7;
  static LOW = 8;
  static HIGH = 9;
  static STEPS = 10;
  static STATUS = 11;
  static TROUBLE = 12;
  static TEXT_AT = 13;
  static TEXT_LENGTH = 14;
  static PRINTED_AT = 15;
  static PRINTED_LENGTH = 16;
  static CLOCK = 17;
  static BUDGET = 18;
  static MEMORY = 19;
  static PROCESS = 20;
  static WORD = 4294967296;

  constructor(instance) {
    this.door = instance.exports.rusterpret;
    this.memory = instance.exports.memory;
    this.encoder = new TextEncoder();
    this.decoder = new TextDecoder();
  }

  give(bytes) {
    const padded = new Uint8Array(Math.ceil(bytes.length / 8) * 8);
    padded.set(bytes);
    const view = new DataView(padded.buffer);
    this.door(Vm.BEGIN, bytes.length, 0);
    for (let at = 0; at < padded.length; at += 8) {
      this.door(Vm.FEED, view.getUint32(at, true), view.getUint32(at + 4, true));
    }
  }

  load(program, target = 0) {
    this.give(program);
    if (this.door(Vm.LOAD, target, 0) !== 0) throw new Error(this.text());
    return this.text();
  }

  start() {
    if (this.door(Vm.START, 0, 0) !== 0) throw new Error(this.text());
  }

  number(value) {
    this.door(Vm.NUMBER, value >>> 0, Math.floor(value / Vm.WORD) >>> 0);
  }

  exact(value) {
    const bits = BigInt.asUintN(64, BigInt(value));
    this.door(Vm.NUMBER, Number(bits & 0xffffffffn), Number(bits >> 32n));
  }

  argument(text) {
    this.give(this.encoder.encode(text));
    this.door(Vm.TEXT, 0, 0);
  }

  call() {
    return this.door(Vm.CALL, 0, 0);
  }

  once() {
    return this.door(Vm.ONCE, 0, 0);
  }

  ask(first, second, third) {
    this.number(first);
    this.number(second);
    this.number(third);
    if (this.door(Vm.CALL, 0, 0) !== 0) throw new Error(this.text());
    return this.answer();
  }

  answer() {
    return (this.door(Vm.HIGH, 0, 0) | 0) * Vm.WORD + this.door(Vm.LOW, 0, 0);
  }

  steps() {
    return this.door(Vm.STEPS, 0, 0);
  }

  status() {
    return this.door(Vm.STATUS, 0, 0);
  }

  trouble() {
    return this.door(Vm.TROUBLE, 0, 0);
  }

  held() {
    return this.door(Vm.MEMORY, 0, 0);
  }

  bytes(at, length) {
    const start = this.door(at, 0, 0);
    return new Uint8Array(this.memory.buffer, start, this.door(length, 0, 0));
  }

  text() {
    return this.decoder.decode(this.bytes(Vm.TEXT_AT, Vm.TEXT_LENGTH));
  }

  printed() {
    return this.decoder.decode(this.bytes(Vm.PRINTED_AT, Vm.PRINTED_LENGTH));
  }

  clock(wall, running) {
    this.door(Vm.CLOCK, wall, running);
  }

  budget(steps) {
    return this.door(Vm.BUDGET, steps, 0);
  }

  process(number) {
    this.door(Vm.PROCESS, number, 0);
  }
}

class Meter {
  static KEPT = 600;
  static CHANGES = 20;
  static TURNS = 5000000;

  constructor() {
    this.times = new Float64Array(Meter.KEPT);
    this.count = 0;
    this.steps = 0;
  }

  add(time, steps) {
    this.times[this.count % Meter.KEPT] = time;
    this.count += 1;
    this.steps += steps;
  }

  get filled() {
    return Math.min(this.count, Meter.KEPT);
  }

  at(share) {
    const sorted = this.times.slice(0, this.filled).sort();
    return sorted.length ? sorted[Math.floor((sorted.length - 1) * share)] : 0;
  }

  static resolution() {
    let smallest = Infinity;
    let last = performance.now();
    let changes = 0;
    for (let turn = 0; turn < Meter.TURNS && changes < Meter.CHANGES; turn += 1) {
      const now = performance.now();
      if (now > last) {
        smallest = Math.min(smallest, now - last);
        last = now;
        changes += 1;
      }
    }
    return Number.isFinite(smallest) ? smallest : 0;
  }
}

class Engine {
  static MODULE = 'vm.wasm';
  static PROGRAM = 'program';
  static TARGETS = ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu', 'aarch64-apple-darwin'];

  constructor(api) {
    this.api = api;
    this.module = null;
    this.size = 0;
    this.program = null;
  }

  async compile() {
    const found = await this.api.bytes(Engine.MODULE);
    if (found.status !== 200) throw new ApiError(found.status, 'http', 'The server did not deliver the interpreter.');
    this.size = found.bytes.length;
    this.module = await WebAssembly.compile(found.bytes);
  }

  async deliver() {
    const began = performance.now();
    const found = await this.api.bytes(Engine.PROGRAM);
    const header = (name) => found.headers.get(name) || '';
    const ready = found.status === 200;
    this.program = {
      bytes: ready ? found.bytes : null,
      report: ready ? '' : new TextDecoder().decode(found.bytes),
      target: Math.max(0, Engine.TARGETS.indexOf(header('X-Rusterpret-Target'))),
      version: header('X-Rusterpret-Version'),
      prepared: header('X-Rusterpret-Prepared'),
      preparation: Number(header('X-Rusterpret-Preparation')),
      sources: header('X-Rusterpret-Sources'),
      loaded: performance.now() - began
    };
    return this.program;
  }

  async page() {
    const vm = new Vm(await WebAssembly.instantiate(this.module, {}));
    vm.load(this.program.bytes, this.program.target);
    vm.start();
    return vm;
  }
}

class Trial {
  static PICTURES = 10000;
  static RUNS = 5;
  static STEP = 1000 / 120;
  static SECTION = 600000;
  static PUSH = 250000;
  static EVERY = 45;

  static run(vm, count) {
    vm.ask(Stage.SIZE, Trial.SECTION, count);
    let steps = 0;
    let now = 1000;
    const began = performance.now();
    for (let picture = 0; picture < Trial.PICTURES; picture += 1) {
      now += Trial.STEP;
      const micros = Math.round(now * Stage.UNIT);
      if (picture % Trial.EVERY === 0) vm.ask(Stage.WHEEL, picture % (2 * Trial.EVERY) === 0 ? Trial.PUSH : -Trial.PUSH, micros);
      vm.ask(Stage.FRAME, 0, micros);
      steps += vm.steps();
      vm.ask(Stage.RESTING, 0, micros);
      steps += vm.steps();
    }
    return { time: (performance.now() - began) / Trial.PICTURES, steps: steps / Trial.PICTURES };
  }

  static all(vm, count) {
    const runs = [];
    for (let run = 0; run < Trial.RUNS; run += 1) runs.push(Trial.run(vm, count));
    runs.sort((first, second) => first.time - second.time);
    return { median: runs[Math.floor(runs.length / 2)].time, least: runs[0].time, most: runs[runs.length - 1].time, steps: runs[0].steps };
  }
}

class Panel {
  static PAUSE = 250;
  static PICTURE = 1000 / 120;
  static TITLE = 'Rusterpret in the browser, probe of 2026-12-05';
  static LABELS = {
    browser: 'browser',
    clock: 'clock of the browser',
    module: 'interpreter',
    program: 'program',
    time: 'time per picture, live',
    steps: 'steps per picture, live',
    share: 'share of a picture, live',
    measured: 'measurement',
    position: 'position'
  };

  constructor(root) {
    this.facts = new Map();
    for (const node of root.querySelectorAll('[data-fact]')) this.facts.set(node.dataset.fact, { node, text: node.textContent });
    this.jumps = Array.from(root.querySelectorAll('[data-action="jump"]'));
    this.report = root.querySelector('[data-role="report"]');
    this.copied = root.querySelector('[data-role="copied"]');
    this.section = -1;
    this.shown = 0;
  }

  text() {
    const lines = [Panel.TITLE];
    for (const [name, label] of Object.entries(Panel.LABELS)) {
      const fact = this.facts.get(name);
      if (fact) lines.push(`${label}: ${fact.text}`);
    }
    lines.push(`user agent: ${Device.agent}`);
    lines.push(`address: ${location.host}, taken ${new Date().toISOString()}`);
    return lines.join('\n');
  }

  write() {
    const text = this.text();
    if (this.report.value !== text) this.report.value = text;
    return text;
  }

  said(text) {
    if (this.copied.textContent !== text) this.copied.textContent = text;
  }

  static micros(time) {
    return `${(time * 1000).toFixed(1)} µs`;
  }

  static share(time) {
    return `${((time / Panel.PICTURE) * 100).toFixed(2)} % of the 8.33 ms a picture has at 120 Hz`;
  }

  static bytes(count) {
    return `${count.toLocaleString('en-US')} bytes`;
  }

  set(name, text) {
    const fact = this.facts.get(name);
    if (!fact || fact.text === text) return;
    fact.text = text;
    fact.node.textContent = text;
  }

  mark(section) {
    if (section === this.section) return;
    this.section = section;
    for (const [index, button] of this.jumps.entries()) {
      if (index === section) button.setAttribute('aria-current', 'true');
      else button.removeAttribute('aria-current');
    }
  }

  live(stage, now, resting) {
    if (!resting && now - this.shown < Panel.PAUSE) return;
    this.shown = now;
    const meter = stage.meter;
    const median = meter.at(0.5);
    const section = stage.height > 0 ? Math.round(stage.position / stage.height) : 0;
    this.mark(section);
    this.set('position', `${stage.position.toFixed(1)} px of ${stage.extent.toFixed(0)} px, section ${section + 1}${resting ? ', resting' : ', moving'}`);
    this.set('time', `median ${Panel.micros(median)}, p95 ${Panel.micros(meter.at(0.95))} over the last ${meter.filled} pictures`);
    this.set('steps', `${Math.round(meter.steps / meter.count)} on average over ${meter.count} pictures`);
    this.set('share', Panel.share(median));
  }

  program(engine, vm) {
    const program = engine.program;
    const kind = program.prepared === 'fresh' ? 'prepared for this request' : 'taken as prepared';
    const size = program.bytes ? `${Panel.bytes(program.bytes.length)}, ` : 'refused by the compiler, ';
    const modules = program.sources ? ` with ${program.sources.split(' ').join(', ')}` : '';
    this.set('program', `scroll.rs${modules}, version ${program.version}, ${size}${kind} in ${program.preparation.toFixed(1)} ms, here after ${program.loaded.toFixed(1)} ms`);
    const held = vm ? `, ${(vm.held() / 1048576).toFixed(1)} MiB of memory for the page` : '';
    this.set('module', `vm.wasm, ${Panel.bytes(engine.size)}${held}`);
  }

  measured(result) {
    this.set('measured', `${Trial.PICTURES.toLocaleString('en-US')} pictures in each of ${Trial.RUNS} runs: median ${Panel.micros(result.median)} per picture (${Panel.micros(result.least)} to ${Panel.micros(result.most)}), ${result.steps.toFixed(0)} steps, ${Panel.share(result.median)}`);
  }
}

class Stage {
  static FRAME = 0;
  static WHEEL = 1;
  static SIZE = 2;
  static RESTING = 3;
  static JUMP = 5;
  static UNIT = 1000;
  static LINE = 16;
  static KEYS = { ArrowDown: 1, PageDown: 1, ' ': 1, ArrowUp: -1, PageUp: -1 };

  constructor(app, root) {
    this.app = app;
    this.root = root;
    this.track = root.querySelector('[data-role="track"]');
    this.progress = root.querySelector('[data-role="progress"]');
    this.count = this.track.children.length;
    this.vm = null;
    this.meter = new Meter();
    this.height = 0;
    this.extent = 0;
    this.position = 0;
    this.drawn = null;
    this.frame = 0;
    this.sizing = 0;
    this.pointer = null;
    this.onFrame = (now) => this.tick(now);
    this.bind();
  }

  bind() {
    const passive = { passive: true };
    this.root.addEventListener('wheel', (e) => this.wheel(e), passive);
    this.root.addEventListener('pointerdown', (e) => this.press(e), passive);
    this.root.addEventListener('pointermove', (e) => this.drag(e), passive);
    for (const type of ['pointerup', 'pointercancel']) this.root.addEventListener(type, (e) => this.release(e), passive);
    document.addEventListener('keydown', (e) => this.key(e));
    window.addEventListener('resize', () => this.resized(), passive);
  }

  static micros(now) {
    return Math.round(now * Stage.UNIT);
  }

  attach(vm) {
    this.vm = vm;
    this.meter = new Meter();
    this.height = 0;
    this.drawn = null;
    this.size();
  }

  detach() {
    this.vm = null;
    cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  send(event, value) {
    if (!this.vm) return;
    try {
      this.vm.ask(event, value, Stage.micros(performance.now()));
      this.wake();
    } catch (error) {
      this.app.failed(error);
    }
  }

  size() {
    if (!this.vm) return;
    const height = this.root.clientHeight;
    if (height === 0 || height === this.height) return;
    this.height = height;
    try {
      this.extent = this.vm.ask(Stage.SIZE, height * Stage.UNIT, this.count) / Stage.UNIT;
      this.wake();
    } catch (error) {
      this.app.failed(error);
    }
  }

  resized() {
    cancelAnimationFrame(this.sizing);
    this.sizing = requestAnimationFrame(() => this.size());
  }

  wheel(e) {
    const scale = e.deltaMode === 1 ? Stage.LINE : e.deltaMode === 2 ? this.height : 1;
    this.send(Stage.WHEEL, Math.round(e.deltaY * scale * Stage.UNIT));
  }

  press(e) {
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    this.pointer = { id: e.pointerId, y: e.clientY };
    this.root.setPointerCapture(e.pointerId);
  }

  drag(e) {
    if (!this.pointer || e.pointerId !== this.pointer.id) return;
    const moved = this.pointer.y - e.clientY;
    if (moved === 0) return;
    this.pointer.y = e.clientY;
    this.send(Stage.WHEEL, Math.round(moved * Stage.UNIT));
  }

  release(e) {
    if (this.pointer && e.pointerId === this.pointer.id) this.pointer = null;
  }

  jump(index) {
    this.send(Stage.JUMP, index);
  }

  key(e) {
    if (this.app.modal.isOpen || e.metaKey || e.ctrlKey || e.altKey) return;
    const here = this.height > 0 ? Math.round(this.position / this.height) : 0;
    if (e.key in Stage.KEYS) this.jump(Math.min(this.count - 1, Math.max(0, here + Stage.KEYS[e.key])));
    else if (e.key === 'Home') this.jump(0);
    else if (e.key === 'End') this.jump(this.count - 1);
    else if (e.key >= '1' && e.key <= String(this.count)) this.jump(Number(e.key) - 1);
  }

  wake() {
    if (this.frame === 0 && this.vm) this.frame = requestAnimationFrame(this.onFrame);
  }

  tick(now) {
    this.frame = 0;
    const vm = this.vm;
    if (!vm) return;
    let resting = false;
    try {
      const micros = Stage.micros(now);
      const began = performance.now();
      vm.clock(Date.now(), now);
      const position = vm.ask(Stage.FRAME, 0, micros);
      let steps = vm.steps();
      resting = vm.ask(Stage.RESTING, 0, micros) === 1;
      steps += vm.steps();
      this.meter.add(performance.now() - began, steps);
      this.position = position / Stage.UNIT;
    } catch (error) {
      this.app.failed(error);
      return;
    }
    this.draw();
    this.app.panel.live(this, now, resting);
    if (!resting) this.wake();
  }

  draw() {
    if (this.position === this.drawn) return;
    this.drawn = this.position;
    const share = this.extent > 0 ? Math.min(1, Math.max(0, this.position / this.extent)) : 0;
    this.track.style.transform = `translate3d(0, ${-this.position}px, 0)`;
    this.progress.style.transform = `scaleX(${share})`;
  }
}

class App {
  constructor() {
    Device.init();
    Compat.init();
    this.lock = new BrowserLock();
    this.api = new Api();
    this.modal = new Modal();
    this.engine = new Engine(this.api);
    this.state = document.querySelector('[data-role="state"]');
    this.page = document.querySelector('[data-role="page"]');
    this.panel = new Panel(this.page);
    this.stage = new Stage(this, document.querySelector('[data-role="stage"]'));
  }

  get actions() {
    return {
      jump: (target) => this.stage.jump(Number(target.dataset.index)),
      measure: (target) => this.measure(target),
      reload: (target) => this.busy(target, () => this.load()),
      copy: (target) => this.busy(target, () => this.copy())
    };
  }

  async copy() {
    const done = await Clipboard.copy(this.panel.write());
    this.panel.said(done ? 'Copied.' : 'The browser did not copy. Select the text above and copy it by hand.');
  }

  bind() {
    document.addEventListener('click', (e) => {
      const target = Dom.closest(e);
      if (!target || target.closest('dialog')) return;
      const handler = this.actions[target.dataset.action];
      if (handler) Promise.resolve().then(() => handler(target)).catch((error) => this.failed(error));
    });
  }

  say(text) {
    if (this.state.textContent !== text) this.state.textContent = text;
  }

  async busy(target, work) {
    target.setAttribute('aria-busy', 'true');
    try {
      await work();
    } finally {
      target.removeAttribute('aria-busy');
    }
  }

  report(heading, text) {
    const again = Dom.el('button', { class: 'btn btn--primary', type: 'button', dataset: { action: 'modal-ok' }, text: 'Load the program again' });
    const body = Dom.el('pre', { class: 'diagnostic', dataset: { selectable: '' }, text });
    const reload = () => this.modal.close().then(() => this.load()).catch((error) => this.failed(error));
    this.modal.open({ title: heading, size: 'lg', body: [body], actions: [again], onOk: reload });
  }

  failed(error) {
    this.stage.detach();
    this.say('The page stopped at an error');
    this.report('The page stopped', error instanceof Error ? error.message : String(error));
  }

  async load() {
    this.say('Asking the server for the program …');
    const program = await this.engine.deliver();
    if (!program.bytes) {
      this.stage.detach();
      this.panel.program(this.engine, null);
      this.say(`scroll.rs version ${program.version} does not compile`);
      this.report('The compiler refused pages/scroll.rs', program.report);
      return;
    }
    const vm = await this.engine.page();
    this.stage.attach(vm);
    this.panel.program(this.engine, vm);
    this.panel.write();
    this.say(`scroll.rs version ${program.version} runs in this browser`);
  }

  async measure(target) {
    if (!this.engine.program || !this.engine.program.bytes) return;
    await this.busy(target, async () => {
      this.panel.set('measured', 'running …');
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const vm = await this.engine.page();
      this.panel.measured(Trial.all(vm, this.stage.count));
      this.panel.write();
    });
  }

  async start() {
    if (!Compat.supported) {
      Compat.showUnsupported();
      return;
    }
    this.bind();
    Animate.show(this.page, { y: 8 });
    this.panel.set('browser', Device.described);
    this.panel.set('clock', `the smallest step it shows is ${Panel.micros(Meter.resolution())}`);
    try {
      await this.engine.compile();
      await this.load();
    } catch (error) {
      this.failed(error);
    }
    this.panel.write();
  }
}

new App().start();
