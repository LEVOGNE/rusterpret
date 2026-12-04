import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

class Past {
  constructor() {
    this.entries = [];
    this.listeners = [];
  }

  get length() {
    return this.entries.length;
  }

  pushState() {
    this.entries.push({ kind: 'state' });
  }

  moved(frame, from) {
    this.entries.push({ kind: 'frame', frame, from });
  }

  forget(frame) {
    this.entries = this.entries.filter((entry) => entry.frame !== frame);
  }

  back() {
    const entry = this.entries.pop();
    if (!entry) return;
    if (entry.kind === 'frame') entry.frame.shown = entry.from;
    else setTimeout(() => this.listeners.forEach((listener) => listener({ type: 'popstate' })), 0);
  }
}

class Part {
  constructor(page, tag) {
    this.page = page;
    this.tagName = String(tag).toUpperCase();
    this.attributes = new Map();
    this.dataset = {};
    this.children = [];
    this.listeners = new Map();
    this.parent = null;
    this.textContent = '';
    this.className = '';
    this.value = '';
    this.readOnly = false;
    this.selectionStart = 0;
    this.selectionEnd = 0;
    this.open = false;
    this.shown = null;
    this.style = { setProperty() {} };
  }

  get isConnected() {
    return this === this.page.body || (this.parent !== null && this.parent.isConnected);
  }

  get hidden() {
    return this.attributes.has('hidden');
  }

  set hidden(value) {
    if (value) this.attributes.set('hidden', '');
    else this.attributes.delete('hidden');
  }

  get src() {
    return this.attributes.get('src') || '';
  }

  set src(value) {
    this.setAttribute('src', value);
  }

  setAttribute(name, value) {
    this.attributes.set(name, String(value));
    if (name === 'src' && this.tagName === 'IFRAME' && this.isConnected) this.load();
  }

  getAttribute(name) {
    return this.attributes.has(name) ? this.attributes.get(name) : null;
  }

  removeAttribute(name) {
    this.attributes.delete(name);
  }

  toggleAttribute(name, on) {
    if (on) this.attributes.set(name, '');
    else this.attributes.delete(name);
  }

  load() {
    if (this.shown !== null) this.page.past.moved(this, this.shown);
    this.shown = this.src;
  }

  arrive() {
    if (this.tagName === 'IFRAME' && this.attributes.has('src')) this.shown = this.src;
    for (const child of this.children) if (child instanceof Part) child.arrive();
  }

  leave() {
    if (this.tagName === 'IFRAME') this.page.past.forget(this);
    for (const child of this.children) if (child instanceof Part) child.leave();
  }

  append(...parts) {
    for (const part of parts) {
      if (part instanceof Part) part.parent = this;
      this.children.push(part);
      if (part instanceof Part && this.isConnected) part.arrive();
    }
  }

  remove() {
    if (!this.parent) return;
    if (this.isConnected) this.leave();
    this.parent.children = this.parent.children.filter((child) => child !== this);
    this.parent = null;
  }

  removeChild(child) {
    if (child instanceof Part) child.remove();
    else this.children = this.children.filter((item) => item !== child);
  }

  replaceWith(next) {
    const parent = this.parent;
    const place = parent.children.indexOf(this);
    this.leave();
    this.parent = null;
    next.parent = parent;
    parent.children[place] = next;
    if (parent.isConnected) next.arrive();
  }

  get firstChild() {
    return this.children[0] || null;
  }

  addEventListener(type, listener) {
    if (!this.listeners.has(type)) this.listeners.set(type, []);
    this.listeners.get(type).push(listener);
  }

  dispatchEvent(event) {
    for (const listener of this.listeners.get(event.type) || []) listener(event);
    return true;
  }

  matches(selector) {
    return selector.split(',').some((choice) => {
      const one = choice.trim();
      const data = one.match(/^\[data-([a-z-]+)(?:="([^"]*)")?\]$/);
      if (data) {
        const key = data[1].replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
        return key in this.dataset && (data[2] === undefined || this.dataset[key] === data[2]);
      }
      if (one.startsWith('.')) return this.className.split(' ').includes(one.slice(1));
      return this.tagName.toLowerCase() === one;
    });
  }

  closest(selector) {
    let part = this;
    while (part) {
      if (part.matches(selector)) return part;
      part = part.parent;
    }
    return null;
  }

  querySelector(selector) {
    for (const child of this.children) {
      if (!(child instanceof Part)) continue;
      if (child.matches(selector)) return child;
      const found = child.querySelector(selector);
      if (found) return found;
    }
    return null;
  }

  focus() {}

  showModal() {
    this.open = true;
  }

  close() {
    this.open = false;
  }

  animate(frames) {
    const leaving = this.tagName === 'DIALOG' && frames[frames.length - 1].opacity === 0;
    return { finished: leaving ? this.page.held() : Promise.resolve(), cancel() {} };
  }

  setRangeText(text, start, end) {
    this.value = this.value.slice(0, start) + text + this.value.slice(end);
    this.selectionStart = start + text.length;
    this.selectionEnd = this.selectionStart;
  }
}

class Page {
  constructor(origin, script) {
    this.origin = origin;
    this.past = new Past();
    this.holding = [];
    this.clicks = [];
    this.kept = new Map();
    this.body = new Part(this, 'body');
    this.state = this.part('span', { role: 'state' });
    this.reset = this.part('button', { action: 'reset' }, { 'aria-disabled': 'true' });
    this.save = this.part('button', { action: 'save' }, { 'aria-disabled': 'true' });
    this.source = this.part('textarea', { role: 'source' });
    this.source.readOnly = true;
    this.panel = this.part('pre', { role: 'diagnostic' }, { hidden: '' });
    this.toasts = this.part('div', { role: 'toast-region' });
    const frame = this.part('iframe', { role: 'preview' }, { sandbox: 'allow-forms allow-scripts', referrerpolicy: 'no-referrer', 'aria-labelledby': 'preview-title' });
    frame.className = 'preview';
    const main = this.part('main');
    main.append(this.source, this.panel, frame);
    this.body.append(this.state, this.reset, this.save, this.part('div', { role: 'offline' }), main, this.toasts);
    const context = this.context();
    vm.createContext(context);
    vm.runInContext(script.replace('new App().start();', 'globalThis.app = new App(); globalThis.started = globalThis.app.start();'), context);
    this.app = context.app;
    this.started = context.started;
  }

  part(tag, dataset = {}, attributes = {}) {
    const part = new Part(this, tag);
    Object.assign(part.dataset, dataset);
    for (const [name, value] of Object.entries(attributes)) part.setAttribute(name, value);
    return part;
  }

  context() {
    const page = this;
    const area = { getItem: (name) => (page.kept.has(name) ? page.kept.get(name) : null), setItem: (name, value) => page.kept.set(name, String(value)), removeItem: (name) => page.kept.delete(name) };
    const window = {
      matchMedia: () => ({ matches: false, addEventListener() {} }),
      addEventListener: (type, listener) => { if (type === 'popstate') page.past.listeners.push(listener); },
      innerWidth: 1280,
      innerHeight: 800,
      devicePixelRatio: 2,
      visualViewport: null,
      scrollTo() {},
      sessionStorage: area
    };
    const document = {
      documentElement: page.part('html'),
      body: page.body,
      activeElement: null,
      createElement: (tag) => new Part(page, tag),
      createTextNode: (text) => text,
      querySelector: (selector) => (page.body.matches(selector) ? page.body : page.body.querySelector(selector)),
      addEventListener: (type, listener) => { if (type === 'click') page.clicks.push(listener); }
    };
    return {
      document,
      window,
      console,
      history: page.past,
      navigator: { userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36', maxTouchPoints: 0, onLine: true, hardwareConcurrency: 8 },
      location: { hostname: '127.0.0.1' },
      getComputedStyle: () => ({ getPropertyValue: (name) => (name.startsWith('--dur') ? '1ms' : 'cubic-bezier(0.2, 0, 0, 1)') }),
      requestAnimationFrame: (run) => setTimeout(run, 0),
      cancelAnimationFrame: clearTimeout,
      CSS: { supports: () => true },
      HTMLDialogElement: class { showModal() {} },
      HTMLTextAreaElement: Part,
      HTMLInputElement: class {},
      HTMLElement: Part,
      Element: Part,
      KeyboardEvent: class {},
      TextEncoder,
      AbortController,
      setTimeout,
      clearTimeout,
      fetch: (address, options) => fetch(new URL(address, page.origin), { ...options, headers: { ...options.headers, ...(options.method === 'POST' ? { Origin: new URL(page.origin).origin, 'Sec-Fetch-Site': 'same-origin' } : {}) } })
    };
  }

  held() {
    return new Promise((resolve) => this.holding.push(resolve));
  }

  async released() {
    for (const resolve of this.holding.splice(0)) resolve();
    await new Promise((resolve) => setTimeout(resolve, 50));
  }

  get frame() {
    return this.body.querySelector('[data-role="preview"]');
  }

  get dialog() {
    return this.body.children.find((child) => child instanceof Part && child.tagName === 'DIALOG') || null;
  }

  get session() {
    return JSON.parse(this.kept.get('rusterpret-playground:session'));
  }

  get notices() {
    return this.toasts.children.map((toast) => toast.querySelector('.toast__text').textContent);
  }

  async settled() {
    for (let turn = 0; turn < 2400 && (this.app.busy || turn < 4); turn += 1) await new Promise((resolve) => setTimeout(resolve, 25));
    if (this.app.busy) throw new Error('the page stayed busy');
  }

  async click(part) {
    for (const listener of this.clicks) listener({ target: part });
    await new Promise((resolve) => setTimeout(resolve, 50));
  }

  async answer(action) {
    const dialog = this.dialog;
    if (!dialog) throw new Error('no dialog is open');
    const button = dialog.querySelector(`[data-action="${action}"]`);
    for (const listener of dialog.listeners.get('click') || []) listener({ target: button });
    await this.settled();
    await this.released();
  }

  type(change) {
    this.source.value = change(this.source.value);
    this.source.dispatchEvent({ type: 'input' });
  }

  key(event) {
    this.source.dispatchEvent({ type: 'keydown', metaKey: false, ctrlKey: false, altKey: false, shiftKey: false, preventDefault() {}, ...event });
  }

  async shows() {
    const frame = this.frame;
    if (frame.hidden || frame.shown === null) return '';
    const reply = await fetch(new URL(frame.shown, this.origin));
    return `${reply.status} ${await reply.text()}`;
  }

  press(id) {
    return fetch(new URL(this.frame.shown, this.origin), { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded', Origin: 'null' }, body: `id=${id}`, redirect: 'manual' });
  }
}

class Check {
  constructor() {
    this.count = 0;
    this.failed = [];
  }

  that(condition, claim, detail = '') {
    this.count += 1;
    if (!condition) this.failed.push(`${claim}${detail === '' ? '' : `: ${detail}`}`);
  }

  same(actual, expected, claim) {
    this.that(actual === expected, claim, `${JSON.stringify(actual)} instead of ${JSON.stringify(expected)}`);
  }
}

class Stand {
  static IDLE = 2;
  static LIFE = 3;

  constructor(program, cache, limits) {
    this.folder = fs.mkdtempSync(path.join(os.tmpdir(), 'rusterpret-page-'));
    this.lines = [];
    this.waiting = [];
    this.child = spawn(program, ['playground', '--port', '0', '--one-address', ...limits], { env: { ...process.env, RUSTERPRET_CACHE: cache, TMPDIR: this.folder }, stdio: ['ignore', 'pipe', 'ignore'] });
    let rest = '';
    this.child.stdout.on('data', (chunk) => {
      const parts = (rest + chunk).split('\n');
      rest = parts.pop();
      for (const line of parts) this.heard(line);
    });
  }

  heard(line) {
    this.lines.push(line);
    this.waiting = this.waiting.filter(({ text, resolve }) => {
      if (!line.includes(text)) return true;
      resolve(line);
      return false;
    });
  }

  logged(text, seconds = 60) {
    const known = this.lines.find((line) => line.includes(text));
    if (known) return Promise.resolve(known);
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`the playground never logged "${text}"`)), seconds * 1000);
      this.waiting.push({ text, resolve: (line) => { clearTimeout(timer); resolve(line); } });
    });
  }

  after(from, text) {
    const known = this.lines.slice(from).find((line) => line.includes(text));
    if (known) return Promise.resolve(known);
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`the playground never logged "${text}"`)), 60000);
      this.waiting.push({ text, resolve: (line) => { clearTimeout(timer); resolve(line); } });
    });
  }

  async origin() {
    return (await this.logged('http://127.0.0.1:')).trim();
  }

  end() {
    this.child.kill('SIGKILL');
    fs.rmSync(this.folder, { recursive: true, force: true });
  }
}

class Run {
  static LABEL = 'const KNOPF: &str = "Erledigt";';
  static RENAMED = 'const KNOPF: &str = "Abhaken";';
  static NOTICE = 'The session had ended. A new one runs your code, and what the page had stored is gone.';

  static async all(page, stand, check) {
    await page.started;
    const first = page.session;
    check.same(page.state.textContent, 'Ready', 'the page is ready after its start');
    check.same(page.frame.shown, first.preview, 'the frame shows the preview of the session');
    check.same(page.past.length, 0, 'the start leaves no entry in the history of the tab');
    check.that((await page.shows()).includes('>Erledigt</button>'), 'the preview shows the example');
    check.same(page.save.getAttribute('aria-disabled'), 'true', 'Save is off while nothing changed');

    await page.press('A-103');
    page.type((text) => text.replace(Run.LABEL, Run.RENAMED));
    check.same(page.state.textContent, 'Not saved', 'a change is named');
    check.same(page.save.getAttribute('aria-disabled'), null, 'Save is on after a change');
    await page.click(page.save);
    await page.settled();
    check.same(page.state.textContent, 'Saved', 'a save is named');
    check.same(page.frame.shown, first.preview, 'the frame shows the same preview after a save');
    check.same(page.past.length, 0, 'a save leaves no entry in the history of the tab');
    const saved = await page.shows();
    check.that(saved.includes('>Abhaken</button>') && !saved.includes('>Erledigt</button>'), 'the preview shows the new label', saved);
    check.that(saved.includes('A-103</strong> Termin bestätigen: erledigt'), 'the case that was done stays done over a save', saved);

    page.type((text) => text.replace('status: 303,', 'status: "303",'));
    page.key({ key: 's', metaKey: true });
    await page.settled();
    check.same(page.state.textContent, 'Does not compile', 'a page that does not compile is named');
    check.that(page.frame.hidden && !page.panel.hidden, 'the diagnostic takes the place of the preview');
    check.that(page.panel.textContent.includes('error[E0308]'), 'the diagnostic is the compiler\'s', page.panel.textContent);
    check.same(page.past.length, 0, 'a diagnostic leaves no entry in the history of the tab');
    page.source.selectionStart = 0;
    page.source.selectionEnd = 0;
    page.key({ key: 'Tab' });
    check.same(page.source.value.slice(0, 8), '    use ', 'the tab key indents');

    const before = page.past.length;
    await page.click(page.reset);
    check.that(page.dialog !== null, 'Reset asks first');
    await page.answer('modal-close');
    check.same(page.session.session, first.session, 'a reset that was not confirmed keeps the session');
    check.same(page.past.length, before, 'a dialog that was closed leaves no entry in the history of the tab');
    const mark = stand.lines.length;
    await page.click(page.reset);
    await page.answer('modal-ok');
    const second = page.session;
    check.that(second.session !== first.session && second.preview !== first.preview, 'a reset starts another session');
    check.same(page.dialog, null, 'the dialog is gone after the reset');
    check.same(page.state.textContent, 'Ready', 'the page is ready after the reset');
    check.same(page.frame.shown, second.preview, 'the frame shows the new preview after the reset');
    check.same(page.past.length, before, 'a reset leaves no entry in the history of the tab');
    page.past.back();
    await new Promise((resolve) => setTimeout(resolve, 20));
    check.same(page.frame.shown, second.preview, 'the frame still shows the new preview after a step back in the history');
    const fresh = await page.shows();
    check.that(fresh.startsWith('200 ') && fresh.includes('>Erledigt</button>') && !fresh.includes(': erledigt'), 'the new session starts with the example', fresh);
    check.that((await fetch(new URL(first.preview, page.origin))).status === 404, 'the preview of the old session has ended');

    await stand.after(mark, `ended after ${Stand.IDLE} s without use`);
    page.type((text) => text.replace(Run.LABEL, Run.RENAMED));
    const length = page.past.length;
    await page.click(page.save);
    await page.settled();
    const third = page.session;
    check.that(third.session !== second.session && third.preview !== second.preview, 'a save after the idle end starts another session');
    check.same(page.state.textContent, 'Saved', 'the save after the idle end is named');
    check.same(page.frame.shown, third.preview, 'the frame shows the preview of the session that took over');
    check.same(page.past.length, length, 'a preview that changes its address leaves no entry in the history of the tab');
    page.past.back();
    await new Promise((resolve) => setTimeout(resolve, 20));
    check.same(page.frame.shown, third.preview, 'a step back in the history does not bring the ended preview back');
    check.same(page.notices.join(' // '), Run.NOTICE, 'after the idle end the visitor is told that the session had ended, and no reason the page does not know');
    const taken = await page.shows();
    check.that(taken.includes('>Abhaken</button>') && !taken.includes(': erledigt'), 'the session that took over runs the code of the visitor', taken);
  }

  static async lasting(page, stand, check) {
    await page.started;
    const first = page.session;
    check.same(page.state.textContent, 'Ready', 'the page with a short lifetime is ready after its start');
    await stand.logged(`ended after ${Stand.LIFE} s, the longest a session lasts`);
    page.type((text) => text.replace(Run.LABEL, Run.RENAMED));
    await page.click(page.save);
    await page.settled();
    const next = page.session;
    check.that(next.session !== first.session && next.preview !== first.preview, 'a save after the longest lifetime starts another session');
    check.same(page.state.textContent, 'Saved', 'the save after the longest lifetime is named');
    check.same(page.notices.join(' // '), Run.NOTICE, 'after the longest lifetime the visitor is told that the session had ended, and no reason the page does not know');
    const taken = await page.shows();
    check.that(taken.includes('>Abhaken</button>'), 'the session that took over after the longest lifetime runs the code of the visitor', taken);
  }

  static async main() {
    const [program, cache, other] = process.argv.slice(2);
    if (!program || !cache) {
      console.error('usage: node page.mjs <rusterpret program> <cache folder> [script of the page]');
      process.exit(2);
    }
    const script = fs.readFileSync(other || path.join(path.dirname(fileURLToPath(import.meta.url)), '../../src/playground/app.js'), 'utf8');
    const idle = new Stand(program, cache, ['--idle', String(Stand.IDLE)]);
    const lasting = new Stand(program, cache, ['--idle', '60', '--lifetime', String(Stand.LIFE)]);
    const check = new Check();
    let code = 0;
    try {
      await Run.all(new Page(await idle.origin(), script), idle, check);
      await Run.lasting(new Page(await lasting.origin(), script), lasting, check);
    } catch (error) {
      check.failed.push(`the run ended after ${check.count} checks: ${error.message}`);
    } finally {
      for (const failure of check.failed) console.error(`failed: ${failure}`);
      code = check.failed.length === 0 ? 0 : 1;
      console.log(`${check.count} checks of the page, ${check.failed.length} failed`);
      idle.end();
      lasting.end();
    }
    process.exit(code);
  }
}

Run.main();
