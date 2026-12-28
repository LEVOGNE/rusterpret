import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import secrets
import signal
import socket
import subprocess
import sys
import threading
import time

root = Path(sys.argv[1]).resolve()
evidence = root / 'evidence'
port = int(os.environ['AZ5_PORT_FIRST'])
last = int(os.environ['AZ5_PORT_LAST'])
assert 21000 <= port <= last <= 21019
token = secrets.token_hex(24)
needle = b'held by the lock '
filler = b'y' * 63 + b'\n'
large = re.compile(rb'(?:y{63}\n)+')
size = 64 << 20
panic_flush = 'the page was stopped while it wrote that buffer out'
expected = {1:'', 2:'open ', 3:'line\nrest ', 4:'w'*1500, 5:'w'*1020+'tail ', 11:'', 12:needle.decode()}
whole = 'thirty-seven bytes stand in a buffer.head\nrest more\n'
count = {'lost': 0, 'rescued': 0, 'whole': 0}
held_count = 0

def clean(value):
    return value.replace(str(root), '<W6>').replace(str(root.parent), '<TMPDIR>').replace(str(Path.home()), '<HOME>').replace(token, '<TOKEN>')

def listeners(pid=None):
    cmd = ['/usr/sbin/lsof', '-nP', '-iTCP', '-sTCP:LISTEN']
    if pid is not None:
        cmd.extend(['-a', '-p', str(pid)])
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode not in (0, 1) or res.stderr:
        raise RuntimeError(clean(res.stderr or f'lsof exit {res.returncode}'))
    return res.stdout

def range_listeners():
    return [int(p) for p in re.findall(r':(\d+) \(LISTEN\)', listeners()) if port <= int(p) <= last]

def observe(pipe):
    global held_count
    digest = hashlib.sha256()
    total = omitted = 0
    with (evidence / 'server.log').open('w', buffering=1) as log:
        for chunk in iter(lambda: pipe.readline(8192), b''):
            digest.update(chunk)
            total += len(chunk)
            held_count += chunk.count(needle)
            if large.fullmatch(chunk):
                omitted += len(chunk)
            else:
                log.write(clean(chunk.decode('utf-8', errors='backslashreplace')))
        log.write(f'\n[stream bytes={total}, SHA-256={digest.hexdigest()}, repetitive bytes omitted={omitted}, held marker occurrences={held_count}]\n')

def request(path, data=None):
    conn = http.client.HTTPConnection('127.0.0.1', port, timeout=300)
    try:
        headers = {'Authorization': f'Bearer {token}', 'Content-Type': 'application/json'} if data else {}
        conn.request('POST' if data else 'GET', path, body=data, headers=headers)
        reply = conn.getresponse()
        return reply.status, reply.read()
    finally:
        conn.close()

def run_case(x):
    before = time.monotonic()
    transport, raw = request('/.rusterpret/api/run', json.dumps({'page': '/', 'arguments': {'x': x}}))
    answer = json.loads(raw)
    printed = answer.get('printed', '').encode()
    message = json.dumps({k:v for k,v in answer.items() if k != 'printed'}, ensure_ascii=False)
    status = answer.get('status')
    size_printed = answer.get('printed_bytes')
    category = None
    if x in expected:
        ok = (status == 500 and 'step limit of 100000000 exceeded' in message
              and 'is not logged' not in message and printed.decode() == expected[x]
              and size_printed == len(printed))
    elif x in (6, 7):
        ok = (status == 500 and 'memory limit' in message and panic_flush in message
              and size_printed == size + (4 if x == 6 else 6)
              and printed == filler * ((1 << 20)//len(filler)))
    else:
        ok = whole.encode().startswith(printed) and size_printed == len(printed)
        if status == 200:
            ok = ok and printed.decode() == whole
            category = 'whole'
        elif status == 500:
            ok = ok and 'depth limit' in message
            category = 'lost' if panic_flush in message else 'rescued'
            ok = ok and (category == 'lost' or bool(printed))
        else:
            ok = False
        if category and ok:
            count[category] += 1
    ok = ok and transport == 200
    diagnostic = {}
    for key in ('body', 'error', 'diagnostics'):
        value = answer.get(key)
        if value is not None:
            serialized = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)
            raw_value = serialized.encode()
            diagnostic[key] = clean(serialized) if len(raw_value) <= 8192 else {
                'bytes': len(raw_value), 'sha256': hashlib.sha256(raw_value).hexdigest(),
                'prefix': clean(serialized[:1000])}
    return {'x': x, 'transport': transport, 'status': status, 'seconds': round(time.monotonic()-before,3),
            'response_bytes': len(raw), 'response_sha256': hashlib.sha256(raw).hexdigest(),
            'printed_bytes': size_printed, 'printed_returned_bytes': len(printed),
            'printed_sha256': hashlib.sha256(printed).hexdigest(),
            'printed': printed.decode() if len(printed) <= 2048 else None,
            'category': category, 'ok': ok, **diagnostic}

started = time.monotonic()
before_ports = range_listeners()
print('Listeners in range before:', before_ports, flush=True)
if port in before_ports:
    raise SystemExit('Fixed port is busy')
env = {k:v for k,v in os.environ.items() if k not in ('CARGO', 'OUT_DIR')
       and (not k.startswith(('CARGO_', 'RUSTERPRET_')) or k == 'CARGO_HOME')}
env.update(RUSTERPRET_CACHE=str(root/'runtime-cache'), RUSTERPRET_TOKEN=token,
           RUSTUP_TOOLCHAIN='nightly-2026-11-14', RUSTERPRET_TETHER='1')
proc = subprocess.Popen([root/'target/debug/rusterpret', '--port', str(port), '--api'],
                        cwd=root/'site', env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                        stderr=subprocess.STDOUT, start_new_session=True)
reader = threading.Thread(target=observe, args=(proc.stdout,))
reader.start()
bad = []
try:
    deadline = started + 180
    while True:
        if proc.poll() is not None or time.monotonic() > deadline:
            raise RuntimeError(f'Server startup failed, child status {proc.poll()}')
        active = listeners(proc.pid)
        bindings = re.findall(r'([^ ]+:\d+) \(LISTEN\)', active)
        if bindings:
            assert bindings == [f'127.0.0.1:{port}'], bindings
            print('Observed own child binding:', bindings, flush=True)
            break
        time.sleep(0.25)
    with (evidence/'cases.jsonl').open('w', buffering=1) as out:
        for x in [1,2,3,4,5,11,6,7,*range(1099,979,-1),12]:
            try:
                result = run_case(x)
            except Exception as exc:
                result = {'x':x, 'error':clean(str(exc)), 'ok':False}
            out.write(json.dumps(result, ensure_ascii=False)+'\n')
            if not result['ok']:
                bad.append(x)
            if x < 100 or not result['ok'] or result.get('category') == 'rescued':
                print(x, result.get('status'), result.get('seconds'), result.get('printed_bytes'),
                      result.get('category'), result.get('ok'), flush=True)
finally:
    proc.stdin.close()
    try:
        proc.wait(timeout=10)
    except subprocess.TimeoutExpired:
        os.killpg(proc.pid, signal.SIGTERM)
        proc.wait(timeout=10)
    reader.join(timeout=10)
    print('Server exit:', proc.returncode, flush=True)
    after_ports = range_listeners()
    print('Listeners in range after:', after_ports, flush=True)
    assert port not in after_ports and not reader.is_alive()
    with socket.socket() as check:
        check.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        check.bind(('127.0.0.1', port))
    print('Port rebind succeeded:', port, flush=True)
    print('Run seconds:',round(time.monotonic()-started,3), flush=True)
print('Depth counts:', count, 'held marker occurrences:', held_count, 'failed inputs:', bad, flush=True)
sys.exit(int(bool(bad) or not all(count.values()) or held_count != 1))
