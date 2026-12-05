import { readFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';

class Glue {
  static script = new URL('./page/app.js', import.meta.url);

  static taken(name) {
    const text = readFileSync(Glue.script, 'utf8');
    const start = text.indexOf(`class ${name} {`);
    const end = text.indexOf('\nclass ', start + 1);
    return new Function(`${text.slice(start, end)}\nreturn ${name};`)();
  }

  static Vm = Glue.taken('Vm');

  static vm(module) {
    return new Glue.Vm(new WebAssembly.Instance(module, {}));
  }
}

class Calls {
  static escaped(text) {
    return text
      .replaceAll('\\', '\\\\')
      .replaceAll('\n', '\\n')
      .replaceAll('\t', '\\t')
      .replaceAll('\r', '\\r');
  }

  static run(vm, program, mode, lines) {
    vm.load(program);
    const kept = mode === 'keep';
    if (kept) {
      vm.start();
    }
    const out = [];
    for (const line of lines) {
      const fields = line.split('\t');
      if (fields[0] === '@clock') {
        vm.clock(Number(fields[1]), Number(fields[2]));
        continue;
      }
      if (fields[0] === '@budget') {
        vm.budget(Number(fields[1]));
        continue;
      }
      if (fields[0] === '@process') {
        vm.process(Number(fields[1]));
        continue;
      }
      for (const field of line === '' ? [] : fields) {
        if (field.startsWith('#')) {
          vm.exact(BigInt(field.slice(1)));
        } else {
          vm.argument(field);
        }
      }
      const kind = kept ? vm.call() : vm.once();
      out.push(
        [
          kind,
          vm.status(),
          vm.trouble(),
          vm.steps(),
          Calls.escaped(vm.text()),
          Calls.escaped(vm.printed()),
        ].join('\t'),
      );
    }
    return out;
  }
}

class Measure {
  static run(module, program, mode, inputs, runs) {
    const kept = mode === 'keep';
    const Vm = Glue.Vm;
    const operation = kept ? Vm.CALL : Vm.ONCE;
    const out = [];
    for (let run = 0; run < runs; run += 1) {
      const vm = Glue.vm(module);
      vm.load(program);
      if (kept) {
        vm.start();
      }
      const times = new Float64Array(inputs.length);
      let steps = 0;
      let sum = 0n;
      for (let at = 0; at < inputs.length; at += 1) {
        const input = inputs[at];
        const began = performance.now();
        for (const value of input) {
          vm.number(value);
        }
        const kind = vm.door(operation, 0, 0);
        const low = vm.door(Vm.LOW, 0, 0);
        const high = vm.door(Vm.HIGH, 0, 0);
        const used = vm.door(Vm.STEPS, 0, 0);
        times[at] = performance.now() - began;
        if (kind !== 0) {
          throw new Error(`call ${at + 1} failed: ${vm.text()}`);
        }
        steps += used;
        const answer = (BigInt(high) << 32n) | BigInt(low);
        sum = BigInt.asUintN(64, (sum << 5n) | (sum >> 59n)) ^ answer;
      }
      const total = times.reduce((whole, time) => whole + time, 0);
      times.sort();
      const at = (share) => Math.round(times[Math.floor(((times.length - 1) * share) / 100)] * 1e6);
      out.push(
        `run ${run + 1} calls ${times.length} steps ${steps} per_call ${(steps / times.length).toFixed(1)} ` +
          `ns_median ${at(50)} ns_p95 ${at(95)} ns_p99 ${at(99)} ns_max ${at(100)} ` +
          `ns_mean ${Math.round((total / times.length) * 1e6)} checksum ${sum.toString(16).padStart(16, '0')}`,
      );
    }
    return out;
  }
}

class Tool {
  static lines(path) {
    const text = readFileSync(path, 'utf8');
    const lines = text.split('\n');
    if (lines.at(-1) === '') {
      lines.pop();
    }
    return lines;
  }

  static run(argv) {
    const [command, modulePath, programPath, mode, inputs, runs] = argv;
    const bytes = readFileSync(modulePath);
    const module = new WebAssembly.Module(bytes);
    if (command === 'about') {
      console.log(`bytes ${bytes.length}`);
      console.log(`imports ${JSON.stringify(WebAssembly.Module.imports(module))}`);
      console.log(`exports ${JSON.stringify(WebAssembly.Module.exports(module))}`);
      return;
    }
    const program = readFileSync(programPath);
    if (command === 'call') {
      const lines = Tool.lines(inputs ?? 0);
      console.log(Calls.run(Glue.vm(module), program, mode, lines).join('\n'));
      return;
    }
    if (command === 'measure') {
      const given = Tool.lines(inputs).map((line) => line.split(/\s+/).filter(Boolean).map(Number));
      console.log(Measure.run(module, program, mode, given, Number(runs)).join('\n'));
      return;
    }
    throw new Error('usage: node vm.mjs about|call|measure <vm.wasm> <program> <once|keep> <inputs> [runs]');
  }
}

Tool.run(process.argv.slice(2));
