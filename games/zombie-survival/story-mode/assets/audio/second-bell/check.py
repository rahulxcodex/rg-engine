from render import *
import hashlib
os.makedirs('shared/downloads',exist_ok=True)
seen={};missing=[];todo=[];total=0
with open('manifest.tsv','w') as f:
 w=csv.writer(f,delimiter='\t')
 w.writerow(list(next(iter(rows.values())))+['source_audio','activity_start','activity_end','loop_candidate','channels','peak_dBFS','lufs_i','approval','sha256'])
 for id,r in rows.items():
  if not Path('meta/'+id).exists():
   missing.append(id)
   y,msg=get(id)
   if msg=='quiet':todo.append([id,int(r['seconds']),r['direction']])
   continue
  p=Path('staging/'+id+'.ogg')
  x,s=sf.read(p)
  assert s==R and len(x)==int(r['seconds'])*R and np.isfinite(x).all()
  peak=abs(x).max();assert .001<peak<1,(id,peak)
  sha=hashlib.sha256(p.read_bytes()).hexdigest()
  if sha in seen:print('duplicate',id,seen[sha])
  seen[sha]=id;total+=len(x)/R
  l=pyln.Meter(R).integrated_loudness(x)
  w.writerow(list(r.values())+json.load(open('meta/'+id))+[1 if x.ndim==1 else 2,round(20*np.log10(peak),2),round(l,2),'pending',sha])
json.dump(todo,open('todo.json','w'))
print(len(seen),total,len(missing),len(todo),missing[:15])
