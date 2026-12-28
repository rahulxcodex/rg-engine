from pathlib import Path
import zipfile
def pack(name,files,compression=zipfile.ZIP_STORED):
 with zipfile.ZipFile('shared/downloads/'+name+'.zip','w',compression,compresslevel=2 if compression else None) as z:
  for f in files:z.write(f)
 with zipfile.ZipFile('shared/downloads/'+name+'.zip') as z:assert z.testzip()==None
info=['missing.tsv','README.txt','manifest.tsv','MODEL_CARD','cast.json','groups.json',*Path('plan').glob('*')]
pack('Second-Bell-OGG',[*info,*sorted(Path('staging').glob('*.ogg')),*Path('extras').glob('*.ogg')])
pack('Second-Bell-WAV',[*info,*sorted(Path('masters').glob('*.wav'))],zipfile.ZIP_DEFLATED)
pack('Second-Bell-production',[*info,*Path('originals').glob('*.wav'),*Path('.').glob('*.py'),'baseline.txt','requirements.txt'],zipfile.ZIP_DEFLATED)
