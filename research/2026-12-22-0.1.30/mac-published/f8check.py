from pathlib import Path
import re,json
w=Path('fwork/raw')
def data(n):return json.loads((w/(n+'.json')).read_text())
def place(s):return re.search(r'panicked at ([^\n]+):\n([^\n]+)',s).groups()
rows=[]
http_segments=re.split(r"^GET /\?case=\d+ -> [^\n]+$", (w/"candidate-http-server.log").read_text(),flags=re.M)
assert len(http_segments)==16
for i in range(15):
 native=data('native-'+str(i));api=data('candidate-api-'+str(i));plain=data('candidate-http-'+str(i))
 page=json.loads(api['body']);caught=7<=i<14;custom=i>=7
 if custom:
  hook=next(x for x in native['stdout'].splitlines() if x.startswith('F8HOOK|'));_,f,l,c,msg=hook.split('|');loc=f'{f}:{l}:{c}'
 else:
  loc,msg=place(native['stderr']);hook=f'panicked at {loc}:\n{msg}'
 locs=None
 if not caught:
  z=page['error']['location'];locs=[place(b)[0] for b in [plain['body'],page['body']]]+[f"{z['file']}:{z['line']}:{z['column']}"]
 checks=dict(status=(native['status'],plain['status'],api['status'],page['status'])==((0,200,200,200) if caught else (101,500,200,500)),hook_api=hook in page['printed'],hook_http=hook in http_segments[i],locations=caught or all(x==loc for x in locs),message=(page['body']==plain['body']=='caught') if caught else (all(place(b)[1]==msg for b in [plain['body'],page['body']]) and page['error']['message']==msg))
 rows.append(dict(case=i,native=loc,body_http=locs and locs[0],body_api=locs and locs[1],error_location=locs and locs[2],checks=checks))
 print(i,loc,locs,checks)
Path('export/F8.json').write_text(json.dumps(rows,indent=2))
