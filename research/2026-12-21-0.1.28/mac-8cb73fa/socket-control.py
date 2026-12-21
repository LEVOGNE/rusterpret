from pathlib import Path
import tempfile,socket,os,subprocess as sp,time,http.client,stat,signal
w=Path(os.environ['W']);port=26057;d=w/'data'
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder, socket.socket(socket.AF_UNIX) as sock:
 os.chdir(folder);sock.bind('socket.txt');sock.listen()
 sp.run(['/usr/bin/mkfifo','pipe.txt'],timeout=3,check=True)
 for file in ['socket','pipe']:
  Path(file+'.rs').write_text('pub fn run() -> usize { include_str!("'+file+'.txt").len() }\n')
 e=dict(os.environ,DYLD_INSERT_LIBRARIES=str(w/'ports.dylib'),RUSTERPRET_TOKEN='local-test-only',RUSTERPRET_CACHE=str(w/'testtarget/tmp/cache'))
 with (d/'Socket-API-Server.log').open('w') as log:
  p=sp.Popen([str(w/'testtarget/debug/rusterpret'),'serve',folder,'--api','--port',str(port)],env=e,stdout=log,stderr=sp.STDOUT,start_new_session=True)
  try:
   deadline=time.monotonic()+35
   while f'{p.pid} {port} 127.0.0.1:{port}' not in (d/'listener.log').read_text().splitlines():
    assert p.poll() is None and time.monotonic()<deadline
    time.sleep(.1)
   with (d/'Socket-API.txt').open('w') as f:
    for file in ['pipe','socket']:
     conn=http.client.HTTPConnection('127.0.0.1',port,timeout=25)
     conn.request('GET','/'+file);rep=conn.getresponse();print(file,rep.status,rep.getheader('x-rusterpret-error'),rep.read().decode(),file=f);conn.close()
  finally:
   if p.poll() is None:p.terminate()
   try:p.wait(timeout=10)
   except sp.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()
 os.chdir(w)
