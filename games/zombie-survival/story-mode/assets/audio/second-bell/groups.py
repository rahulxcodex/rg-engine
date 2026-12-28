import csv,json
groups=[]
for r in csv.DictReader(open('plan/takes.tsv'),delimiter='\t'):
 if r['speaker'] or r['id'].startswith('music_'):continue
 s=int(r['seconds'])
 if not groups or groups[-1][-1]['end']+s+3>48 or s>=8 or groups[-1][0]['end']>=8:groups.append([])
 g=groups[-1];a=g[-1]['end']+3 if g else 0
 g.append(dict(id=r['id'],start=a,end=a+s,description=r['direction']))
json.dump(groups,open('groups.json','w'))
print(len(groups))
