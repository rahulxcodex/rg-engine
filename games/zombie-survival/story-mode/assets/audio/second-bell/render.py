def encode(path,y,*args,**kwargs):
 with sf.SoundFile(path,'w',48000,1 if y.ndim==1 else 2,subtype='VORBIS',compression_level=.42) as out:
  for j in range(0,len(y),48000):out.write(y[j:j+48000])
import soundfile as sf,numpy as np,csv,json,os,re,pyloudnorm as pyln
from scipy import signal
from pathlib import Path
R=48000
rows={r['id']:r for r in csv.DictReader(open('plan/takes.tsv'),delimiter='\t')}
groups=json.load(open('groups.json'))
idx={a['id']:(i,a) for i,g in enumerate(groups) for a in g}
def modal(n,f,times,decay):
 y=np.zeros(n)
 for j,t in enumerate(times):
  a=int(t*R);u=np.arange(n-a)/R
  for k,h in enumerate([1,1.512,2.017,2.71,3.98,5.46,6.9]):
   y[a:]+=(1-.12*j)*np.sin(2*np.pi*f*h*u)*np.exp(-u*(1+k*.36)/decay)/(1+.48*k)
  y[a:a+480]+=np.random.default_rng(123+j).normal(size=480)*.37*np.exp(-np.arange(480)/102)
 return y
cues={'cup_three':(867,[0,.32,.72],.115),'cup_lev':(856,[0,.46],.12),'cup_inez':(880,[0,.68],.15),'ana_pipe':(496,[0,.55],.21),'pipe_dinner':(358,[0],.24),'far_signal':(266,[0],1.32),'camp_arrival':(416,[.14],1.03),'sfx_second_bell_double':(228,[0,1.8],1.17)}
for j,f in enumerate([938,612,1315,393,709,546]):cues['s11_cup_'+str(j+1)]=(f,[0],.038 if j==4 else .36)
def get(id):
 r=rows[id];n=int(r['seconds'])*R
 if id in cues:return modal(n,*cues[id]),'modal synthesis'
 if id=='first_call':
  t=np.arange(n)/R
  return (np.sin(2*np.pi*1172*t)+.28*np.sin(2*np.pi*2344*t))*np.clip((.74-t)*55,0,1),'electronic pulse'
 if id=='s24_air':
  t=np.arange(n)/R
  return signal.lfilter([1],[1,-.88],np.random.default_rng(0).normal(size=n))*(1+.09*np.sin(15*t)),'filtered air'
 if r['speaker']:path='masters/'+id+'.wav';a=0;src='Piper LibriTTS-R'
 elif id in idx:
  i,item=idx[id];a=item['start']*R;path='originals/fx%d.wav'%i;src='Sound fx%d'%i
  if os.path.exists('originals/'+id+'.wav'):path='originals/'+id+'.wav';a=0;src='Sound solo'
 else:path='originals/'+id+'.wav';a=0;src='Sound score'
 if not os.path.exists(path):return None,'missing'
 with sf.SoundFile(path) as f:
  if f.frames<n+a or f.samplerate!=R:return None,'incomplete'
  f.seek(a);y=f.read(n)
 if y.ndim==2 and not (id.startswith(('amb_','music_')) or 47<=int(r['batch'][1:])<=49):y=y.mean(axis=1)
 if np.max(abs(y))<.002 or np.std(y)<.00014:return None,'quiet'
 return y,src
def render(id,y,src):
 r=rows[id];speech=bool(r['speaker']);loop=not speech and ('loop' in r['direction'].lower() and not id.startswith('gear_') or id.startswith('amb_'))
 y=y-y.mean(axis=0)
 if loop:
  k=min(len(y)//10,12000);v=np.linspace(0,1,k).reshape((-1,)+(1,)*(y.ndim-1))
  y[:k]=v*y[:k]+(1-v)*y[-k:][::-1]
 else:
  y[:48]*=np.linspace(0,1,48).reshape((-1,)+(1,)*(y.ndim-1))
  y[-1440:]*=np.linspace(1,0,1440).reshape((-1,)+(1,)*(y.ndim-1))
 y*=.78/abs(y).max()
 if not speech:sf.write('masters/'+id+'.wav',y,R,subtype='PCM_24')
 loud=pyln.Meter(R).integrated_loudness(y)
 y*=min(1,10**((-18-loud)/20))
 encode('staging/'+id+'.ogg',y,R,format='OGG',subtype='VORBIS',compression_level=.42)
 x,s=sf.read('staging/'+id+'.ogg')
 assert s==R and x.shape==y.shape and np.isfinite(x).all() and abs(x).max()>.001
 if abs(x).max()>.85:encode('staging/'+id+'.ogg',y*.80/abs(x).max(),R,format='OGG',subtype='VORBIS',compression_level=.42)
 t=np.flatnonzero(abs(y if y.ndim==1 else y.mean(axis=1))>.012)
 Path('meta/'+id).write_text(json.dumps([src,round(t[0]/R,3),round(t[-1]/R,3),loop]))
if __name__=='__main__':
 os.makedirs('meta',exist_ok=True)
 for id in rows:
  if os.path.exists('meta/'+id):continue
  y,src=get(id)
  if y is None:print(id,src,flush=True);continue
  render(id,y,src)
