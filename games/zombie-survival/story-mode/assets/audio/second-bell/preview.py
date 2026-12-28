from render import *
parts=[]
for id in ['music_main_menu_second_bell','vo_m01_booth_0_12_inez_153_1','vo_m01_booth_0_12_lev_153_2','cup_three','ana_pipe','amb_civic_steps','inf_walker_alert_1','step_gravel_1','music_combat_hold_shutter','sfx_second_bell_double']:
 y=sf.read('staging/'+id+'.ogg')[0]
 if y.ndim==1:y=np.stack([y,y],axis=1)
 n=min(len(y),R*6,int((json.load(open('meta/'+id))[2]+.16)*R))
 y=y[:n]*min(1,10**((-20-pyln.Meter(R).integrated_loudness(y))/20))
 y[-min(n//5,12000):]*=np.linspace(1,0,min(n//5,12000))[:,None]
 parts.extend([y,np.zeros((14400,2))])
sf.write('shared/downloads/Preview.wav',np.concatenate(parts),R)
