import { readFileSync, writeFileSync } from 'node:fs';
import { setTimeout as pause } from 'node:timers/promises';
import vm from 'node:vm';

class Api {
  constructor(origin) {
    this.origin = origin;
  }

  asset(path, options) {
    return fetch(new URL(path, this.origin), { cache: options.cache });
  }
}

class Part {
  static VOID = new Set(['meta', 'link', 'br', 'hr', 'img', 'input']);

  constructor(page, tag) {
    this.page = page;
    this.tagName = tag.toUpperCase();
    this.tag = tag;
    this.attributes = new Map();
    this.dataset = {};
    this.children = [];
    this.parent = null;
    this.listeners = new Map();
    this.style = { writes: 0, values: new Map() };
    this.style.setProperty = (name, value) => this.style.values.set(name, value);
    this.own = '';
    this.className = '';
    this.hidden = false;
    this.open = false;
    this.clientHeight = 0;
    this.captured = [];
    let transform = '';
    Object.defineProperty(this.style, 'transform', {
      get: () => transform,
      set: (value) => {
        transform = value;
        this.style.writes += 1;
      },
    });
  }

  get isConnected() {
    return this === this.page.root || (this.parent !== null && this.parent.isConnected);
  }

  get textContent() {
    return this.own + this.children.map((child) => child.textContent).join('');
  }

  set textContent(value) {
    this.children = [];
    this.own = String(value);
  }

  get firstChild() {
    return this.children[0] ?? null;
  }

  setAttribute(name, value) {
    if (name.startsWith('data-')) this.dataset[name.slice(5)] = String(value);
    else if (name === 'class') this.className = String(value);
    else this.attributes.set(name, String(value));
  }

  getAttribute(name) {
    if (name.startsWith('data-')) return this.dataset[name.slice(5)] ?? null;
    return this.attributes.get(name) ?? null;
  }

  removeAttribute(name) {
    this.attributes.delete(name);
  }

  toggleAttribute(name, force) {
    if (force) this.attributes.set(name, '');
    else this.attributes.delete(name);
  }

  append(...parts) {
    for (const part of parts) {
      if (typeof part === 'string') {
        this.own += part;
        continue;
      }
      part.parent = this;
      this.children.push(part);
    }
  }

  removeChild(part) {
    this.children = this.children.filter((child) => child !== part);
    part.parent = null;
  }

  remove() {
    if (this.parent) this.parent.removeChild(this);
  }

  contains(part) {
    return part === this || this.children.some((child) => child.contains(part));
  }

  addEventListener(type, listener) {
    if (!this.listeners.has(type)) this.listeners.set(type, []);
    this.listeners.get(type).push(listener);
  }

  fire(type, event = {}) {
    const whole = { type, target: this, key: '', preventDefault() {}, stopImmediatePropagation() {}, ...event };
    for (let part = this; part; part = part.parent) {
      for (const listener of part.listeners.get(type) ?? []) listener(whole);
    }
    for (const listener of this.page.listeners.get(type) ?? []) listener(whole);
  }

  holds(simple) {
    const found = simple.match(/^([a-z0-9]*)(?:\[([a-z-]+)(?:="([^"]*)")?\])?$/);
    if (!found) return false;
    const [, tag, name, value] = found;
    if (tag && tag !== this.tag) return false;
    if (!name) return true;
    const own = this.getAttribute(name);
    return own !== null && (value === undefined || own === value);
  }

  matches(selector) {
    return selector.split(',').some((simple) => this.holds(simple.trim()));
  }

  closest(selector) {
    for (let part = this; part; part = part.parent) {
      if (part.matches(selector)) return part;
    }
    return null;
  }

  querySelectorAll(selector) {
    const found = [];
    for (const child of this.children) {
      if (child.matches(selector)) found.push(child);
      found.push(...child.querySelectorAll(selector));
    }
    return found;
  }

  querySelector(selector) {
    return this.querySelectorAll(selector)[0] ?? null;
  }

  setPointerCapture(id) {
    this.captured.push(id);
  }

  focus() {
    this.page.active = this;
  }

  select() {
    this.page.selected = this;
  }

  showModal() {
    this.open = true;
  }

  close() {
    this.open = false;
  }

  animate() {
    return { finished: Promise.resolve(), cancel() {} };
  }
}

class Page {
  static TOKENS = { '--dur-instant': '80ms', '--dur-fast': '140ms', '--dur-base': '200ms', '--dur-slow': '320ms' };

  constructor(origin, folder) {
    this.api = new Api(origin);
    this.folder = folder;
    this.listeners = new Map();
    this.frames = [];
    this.asked = 0;
    this.active = null;
    this.root = new Part(this, 'html');
    this.read(readFileSync(new URL('index.html', folder), 'utf8'));
    this.body = this.root.querySelector('body');
  }

  read(markup) {
    let current = this.root;
    for (const found of markup.matchAll(/<(\/?)([a-z0-9]+)((?:"[^"]*"|[^>"])*)>|([^<]+)/gi)) {
      const [, closing, tag, attributes, text] = found;
      if (text !== undefined) {
        if (text.trim() && current !== this.root) current.own += text.replace(/\s+/g, ' ');
        continue;
      }
      if (tag.toLowerCase() === 'html' || tag.toLowerCase() === 'doctype') continue;
      if (closing) {
        current = current.parent ?? this.root;
        continue;
      }
      const part = new Part(this, tag.toLowerCase());
      for (const pair of attributes.matchAll(/([a-z-]+)(?:="([^"]*)")?/gi)) part.setAttribute(pair[1], pair[2] ?? '');
      current.append(part);
      if (!Part.VOID.has(part.tag)) current = part;
    }
  }

  listen(type, listener) {
    if (!this.listeners.has(type)) this.listeners.set(type, []);
    this.listeners.get(type).push(listener);
  }

  context() {
    const page = this;
    class Element {
      static [Symbol.hasInstance](value) {
        return value instanceof Part;
      }
    }
    Element.prototype.animate = () => {};
    class HTMLElement extends Element {}
    class HTMLInputElement {}
    class HTMLDialogElement {}
    HTMLDialogElement.prototype.showModal = () => {};
    const window = {
      innerWidth: 1280,
      innerHeight: 800,
      devicePixelRatio: 1,
      matchMedia: () => ({ matches: false, addEventListener() {} }),
      addEventListener: (type, listener) => page.listen(type, listener),
      scrollTo() {},
    };
    const document = {
      documentElement: page.root,
      get body() {
        return page.body;
      },
      get activeElement() {
        return page.active;
      },
      createElement: (tag) => new Part(page, tag),
      createTextNode: (text) => text,
      querySelector: (selector) => page.root.querySelector(selector),
      addEventListener: (type, listener) => page.listen(type, listener),
    };
    return vm.createContext({
      window,
      document,
      navigator: { userAgent: 'Node stand-in', maxTouchPoints: 0, onLine: true, hardwareConcurrency: 8 },
      location: { hostname: '127.0.0.1' },
      history: { pushState() {}, back() {} },
      getComputedStyle: () => ({ getPropertyValue: (name) => Page.TOKENS[name] ?? 'cubic-bezier(0, 0, 0, 1)' }),
      CSS: { supports: () => true },
      Element,
      HTMLElement,
      HTMLInputElement,
      HTMLDialogElement,
      PointerEvent: class {},
      KeyboardEvent: class {},
      WebAssembly,
      TextEncoder,
      TextDecoder,
      performance,
      Date,
      Promise,
      setTimeout,
      console,
      fetch: (path, options) => page.api.asset(path, options),
      requestAnimationFrame: (callback) => {
        page.asked += 1;
        page.frames.push({ id: page.asked, callback });
        return page.asked;
      },
      cancelAnimationFrame: (id) => {
        page.frames = page.frames.filter((frame) => frame.id !== id);
      },
    });
  }

  start() {
    vm.runInContext(readFileSync(new URL('app.js', this.folder), 'utf8'), this.context(), { filename: 'app.js' });
  }

  fact(name) {
    return this.root.querySelector(`[data-fact="${name}"]`).textContent;
  }

  get state() {
    return this.root.querySelector('[data-role="state"]').textContent;
  }

  async until(claim, holds) {
    for (let turn = 0; turn < 2000; turn += 1) {
      if (holds()) return;
      const waiting = this.frames.splice(0);
      for (const frame of waiting) frame.callback(performance.now());
      await pause(5);
    }
    throw new Error(`never reached: ${claim} (state: ${this.state})`);
  }

  pictures(from, most = 3000) {
    let now = from;
    let count = 0;
    const seen = [];
    const track = this.root.querySelector('[data-role="track"]');
    while (this.frames.length > 0 && count < most) {
      const waiting = this.frames.splice(0);
      now += 1000 / 120;
      for (const frame of waiting) frame.callback(now);
      count += 1;
      seen.push(Number((track.style.transform.match(/, (-?[0-9.e-]+)px/) ?? [0, 0])[1]));
    }
    return { count, now, seen };
  }
}

class Check {
  constructor() {
    this.passed = 0;
    this.failed = [];
  }

  that(holds, claim, detail = '') {
    if (holds) this.passed += 1;
    else this.failed.push(claim);
    console.log(`${holds ? 'ok  ' : 'FAIL'} ${claim}${detail ? ` (${detail})` : ''}`);
  }
}

class Visit {
  static async run(origin, source) {
    const check = new Check();
    const original = readFileSync(source, 'utf8');
    const module = new URL('curve.rs', `file://${source}`).pathname;
    const curve = readFileSync(module, 'utf8');
    const page = new Page(origin, new URL('./page/', import.meta.url));
    const stage = page.root.querySelector('[data-role="stage"]');
    const track = page.root.querySelector('[data-role="track"]');
    const progress = page.root.querySelector('[data-role="progress"]');
    const press = (action, index = 0) => page.root.querySelectorAll(`[data-action="${action}"]`)[index].fire('click');
    const farthest = (run) => Math.max(...run.seen.map((value) => -value));
    stage.clientHeight = 600;
    try {
      page.start();
      await page.until('the program runs', () => page.state.includes('runs in this browser'));
      check.that(page.root.querySelector('dialog') === null, 'the page starts without a dialog');
      check.that(/scroll\.rs with curve\.rs, version \d+, [\d,]+ bytes/.test(page.fact('program')), 'the page names the program it got and the module it was built from', page.fact('program'));
      check.that(/ on /.test(page.fact('browser')), 'the page names the browser', page.fact('browser'));
      const text = page.root.querySelector('[data-role="report"]');
      check.that(text.value.includes('time per picture, live: ') && text.value.includes('user agent: '), 'the numbers stand as text to copy', text.value.split('\n').length + ' lines');
      check.that(/vm\.wasm, [\d,]+ bytes, \d+\.\d MiB/.test(page.fact('module')), 'the page names the interpreter it got', page.fact('module'));
      check.that(/µs/.test(page.fact('clock')), 'the page shows the step of the clock', page.fact('clock'));
      let run = page.pictures(1000);
      check.that(page.frames.length === 0, 'a resting page asks for no further picture', `${run.count} pictures until rest`);
      check.that(track.style.transform === 'translate3d(0, 0px, 0)', 'the page starts at the top', track.style.transform);

      stage.fire('wheel', { deltaY: 300, deltaMode: 0 });
      check.that(page.frames.length === 1, 'a wheel event asks for exactly one picture');
      const writes = track.style.writes;
      run = page.pictures(run.now);
      check.that(track.style.transform === 'translate3d(0, -600px, 0)', 'a turn of 300 px comes to rest on the second section', track.style.transform);
      check.that(progress.style.transform === 'scaleX(0.25)', 'the progress follows', progress.style.transform);
      check.that(track.style.writes - writes <= run.count, 'the transform is written at most once per picture', `${track.style.writes - writes} writes in ${run.count} pictures`);
      check.that(farthest(run) <= 600.5, 'with the damping of the file the curve does not pass its target', `largest ${farthest(run)} px`);
      check.that(/section 2, resting/.test(page.fact('position')), 'the page names its place', page.fact('position'));
      check.that(/median \d+\.\d µs, p95 \d+\.\d µs/.test(page.fact('time')), 'the page shows the time per picture', page.fact('time'));
      check.that(/^\d+ on average/.test(page.fact('steps')), 'the page shows the steps per picture', page.fact('steps'));
      const second = page.root.querySelectorAll('[data-action="jump"]')[1];
      check.that(second.attributes.get('aria-current') === 'true', 'the button of the section is marked');

      press('jump', 4);
      await pause(0);
      run = page.pictures(run.now);
      check.that(track.style.transform === 'translate3d(0, -2400px, 0)', 'a jump to the fifth section arrives there', track.style.transform);

      page.root.fire('keydown', { key: 'Home' });
      run = page.pictures(run.now);
      check.that(track.style.transform === 'translate3d(0, 0px, 0)', 'the Home key returns to the top', track.style.transform);

      stage.fire('pointerdown', { pointerId: 7, pointerType: 'touch', clientY: 400 });
      stage.fire('pointermove', { pointerId: 7, pointerType: 'touch', clientY: 20 });
      stage.fire('pointerup', { pointerId: 7, pointerType: 'touch', clientY: 20 });
      run = page.pictures(run.now);
      check.that(track.style.transform === 'translate3d(0, -600px, 0)', 'a drag of 380 px comes to rest on the second section', track.style.transform);

      press('measure');
      await page.until('the measurement ends', () => /per picture/.test(page.fact('measured')));
      check.that(/10,000 pictures in each of 5 runs: median \d+\.\d µs per picture/.test(page.fact('measured')), 'the measurement reports its result', page.fact('measured'));
      check.that(text.value.includes(page.fact('measured')), 'the text to copy holds the measurement');
      press('copy');
      await page.until('the copy is answered', () => page.root.querySelector('[data-role="copied"]').textContent !== '');
      check.that(page.selected !== undefined, 'without a clipboard the page copies through a hidden field', page.root.querySelector('[data-role="copied"]').textContent);

      writeFileSync(module, curve.replace('const DAMPING: f64 = 22.0;', 'const DAMPING: f64 = 5.0;'));
      const before = page.fact('program');
      press('reload');
      await page.until('the changed program runs', () => page.fact('program') !== before && page.state.includes('runs in this browser'));
      check.that(/prepared for this request/.test(page.fact('program')), 'a change of the module alone prepares the page again', page.fact('program'));
      run = page.pictures(run.now);
      stage.fire('wheel', { deltaY: 600, deltaMode: 0 });
      run = page.pictures(run.now);
      check.that(farthest(run) > 620, 'with less damping the same kind of turn passes its target and swings back', `largest ${farthest(run)} px`);
      check.that(track.style.transform === 'translate3d(0, -600px, 0)', 'and it comes to rest on the second section', track.style.transform);

      writeFileSync(module, curve.replace('let step = left.min(Self::STEP);', 'let step: u32 = left.min(Self::STEP);'));
      press('reload');
      await page.until('the diagnostic shows', () => page.root.querySelector('dialog') !== null);
      const dialog = page.root.querySelector('dialog');
      const report = dialog.querySelector('pre').textContent;
      check.that(report.includes('E0308') && report.includes('mismatched types'), 'a type error shows the diagnostic of the compiler', report.split('\n').slice(0, 4).join(' / '));
      check.that(/curve\.rs:\d+:\d+/.test(report), 'the diagnostic names the place in the module', (report.match(/curve\.rs:\d+:\d+/) ?? [''])[0]);
      check.that(page.state.includes('does not compile'), 'the page says that the file does not compile', page.state);
      check.that(dialog.querySelector('pre').getAttribute('data-selectable') !== null, 'the diagnostic can be selected');
      stage.fire('wheel', { deltaY: 300, deltaMode: 0 });
      check.that(page.frames.length === 0, 'without a program a wheel event asks for no picture');

      writeFileSync(module, curve);
      dialog.querySelector('[data-action="modal-ok"]').fire('click');
      await page.until('the corrected program runs', () => page.root.querySelector('dialog') === null && page.state.includes('runs in this browser'));
      run = page.pictures(run.now);
      stage.fire('wheel', { deltaY: 300, deltaMode: 0 });
      run = page.pictures(run.now);
      check.that(track.style.transform === 'translate3d(0, -600px, 0)', 'after the correction the page scrolls again', track.style.transform);
    } finally {
      writeFileSync(source, original);
      writeFileSync(module, curve);
    }
    console.log(`${check.passed} checks passed, ${check.failed.length} failed`);
    process.exitCode = check.failed.length === 0 ? 0 : 1;
  }
}

await Visit.run(process.argv[2], process.argv[3]);
