import csv,re,numpy as np,soundfile as sf,os,json
from scipy import signal
import piper_tts as p,onnxruntime as ort
opts=ort.SessionOptions();opts.intra_op_num_threads=1
orig=ort.InferenceSession
ort.InferenceSession=lambda path,*a,**kw:orig(path,opts,providers=['CPUExecutionProvider'])
v=p.PiperVoice.load('voice.onnx')
def say(txt,i,l=1):
 return np.concatenate([a.audio_float_array for a in v.synthesize(txt,p.SynthesisConfig(speaker_id=i,length_scale=l,sentence_silence=.09))])
def pitch(y):
 z=[]
 for x in np.lib.stride_tricks.sliding_window_view(y,1024)[::400]:
  if np.std(x)<.025:continue
  a=signal.correlate(x,x,method='fft')[1023:]
  k=76+np.argmax(a[76:286])
  if a[k]>.38*a[0]:z.append(22050/k)
 return np.median(z)
if not os.path.exists('cast.json'):
 pool={}
 for i in range(68):
  y=say('We have to get the others home.',i);pool[i]=pitch(y)
  print(i,pool[i],flush=True)
 cast={}
 for l in open('plan/cast.md'):
  if 'wpm' not in l:continue
  name=l.split(' (')[0];w,h=map(int,re.findall(r'(\d+) (?:wpm|Hz)',l)[:2])
  i=min(pool,key=lambda k:abs(pool[k]-h))
  cast[name]=[i,w,h,pool.pop(i)]
 json.dump(cast,open('cast.json','w'),indent=2)
cast=json.load(open('cast.json'))
baseline={l.split()[0]:float(l.split()[1]) for l in open('baseline.txt')}
from render import render
os.makedirs('paced',exist_ok=True)
for r in csv.DictReader(open('plan/takes.tsv'),delimiter='\t'):
 if not r['speaker']:continue
 path='masters/'+r['id']+'.wav'
 if os.path.exists('paced/'+r['id']):continue
 i,w,h,f=cast[r['speaker']]
 t=r['text'].replace('Inez','Ee-nez').replace('Orra','Orah').replace('Saye','Say').replace('Ivo','Eye-vo')
 n=int(float(r['seconds'])*48000)
 l=np.clip(160/w,.95,1.29)
 target=min(n/48000-.23,max(.68,len(t.split())*60/w))
 l=np.clip(l*target/baseline[r['id']],1.02,2.32)
 for j in range(3):
  y=say(t,i,l)
  m=int(len(y)*48000/22050)
  if m<n-7200:break
  l*=.97*(n-7200)/m
 y=signal.resample_poly(y,320,147)
 if len(y)>n-6000:y=signal.resample(y,n-6000)
 print(r['id'],len(y)/48000,l,flush=True)
 y=np.pad(y,(4800,n-4800-len(y)))*.76
 sf.write(path,y,48000,subtype='PCM_24')
 render(r['id'],y,'Piper LibriTTS-R')
 open('paced/'+r['id'],'w').write(str(l))
