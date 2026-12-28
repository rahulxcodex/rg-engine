from render import *
todo=[]
for id in idx:
 if Path('meta/'+id).exists():continue
 y,msg=get(id)
 if msg=='quiet':todo.append([id,int(rows[id]['seconds']),rows[id]['direction']])
print(json.dumps(todo))
