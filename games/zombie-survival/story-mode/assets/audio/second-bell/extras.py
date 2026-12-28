from render import *
os.makedirs('extras',exist_ok=True)
def read(id):return sf.read('masters/'+id+'.wav')[0]
def save(id,y):encode('extras/'+id+'.ogg',y,R,subtype='VORBIS',compression_level=.4)
if all(os.path.exists('meta/'+k) for k in ['forest_minute','bird_mark','false_horn']):
 y=read('forest_minute')*.25
 for t in [14,44]:y[t*R:(t+4)*R]+=.46*read('bird_mark')
 save('s20_reference',y)
 y[28*R:34*R]+=.48*read('false_horn')
 save('s20_altered',y)
if os.path.exists('meta/tin_rattle'):save('tin_rattle_10s',np.tile(np.r_[read('tin_rattle'),np.zeros(R)],5))
render('listener',modal(3*R,704,[0,.3],.009),'modal synthesis')
y=np.zeros(6*R)
for j,(offset,f) in enumerate([(0,873),(.6,734),(1.5,987)]):
 for a in np.arange(offset,4.6 if j==0 else 5.8,1.85):
  for t in np.arange(a,min(a+.79,5.91),.068):
   b=round(t*R);e=min(len(y),b+int(.38*R))
   y[b:e]+=modal(e-b,f*(1+.028*(int(t*15)%2)),[0],.092)
render('phones',y,'modal synthesis')
rng=np.random.default_rng(104)
t=np.arange(8*R)/R
y=signal.sosfilt(signal.butter(3,[370,8300],fs=R,btype='bandpass',output='sos'),rng.normal(size=len(t)))
y*=.76+.06*np.sin(2*np.pi*2*t)+.12*np.sin(2*np.pi*.625*t)
render('road',y,'filtered tire noise')
t=np.arange(R)/R
y=signal.sosfilt(signal.butter(2,[1650,7300],fs=R,btype='bandpass',output='sos'),rng.normal(size=R))
render('ui_move',(y+.5*np.sin(2*np.pi*1030*t))*np.exp(-t*74),'paper tick synthesis')
