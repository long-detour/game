"""The ground's photographs: NAME.webp (colour; how high in alpha) and NAME_n.webp (normal x, y, roughness). With names, only those."""
import sys,cv2,numpy as np
from PIL import Image
D='refs/dl/';S=1024
rd=lambda n,m:cv2.imread(f'{D}T_{n}_{m}.jpg')[...,::-1].astype('f4')/255
def go(out,n,mean,sat,flat,size=S,con=1.0,steep=1.0,tall=0):
    if sys.argv[1:] and out not in sys.argv[1:]: return
    c=rd(n,'Diffuse')**2.2;h=rd(n,'Displacement')[...,:1];nr=np.clip((rd(n,'nor_gl')-.5)*steep+.5,0,1);r=rd(n,'Rough')[...,:1]
    # even out blotches wider than a tenth of the picture: they show as a repeating pattern
    t=np.tile(c,(3,3,1));k=c.shape[0];low=cv2.GaussianBlur(cv2.resize(t,(k*3//8,k*3//8),interpolation=cv2.INTER_AREA),(0,0),k/8/10);low=cv2.resize(low,(k*3,k*3))[k:2*k,k:2*k]
    c=c*((c.mean((0,1))/low)**flat);g=c.mean(2,keepdims=True);c=g+(c-g)*sat;c=c.mean((0,1))+(c-c.mean((0,1)))*con;c=np.clip(c,.002,1)*(np.array(mean)/c.mean((0,1)))
    rs=lambda x:cv2.resize(x,(size,size),interpolation=cv2.INTER_AREA).reshape(size,size,-1)
    h=np.clip(.5+(h-h.mean())/h.std()*tall,0,1) if tall else (h-h.min())/(np.ptp(h)+1e-6)
    im=np.dstack([np.clip(rs(c),0,1)**(1/2.2),rs(h)*.96+.04]);Image.fromarray((np.clip(im,0,1)*255+.5).astype('u1')).save(f'art/ground/{out}.webp',quality=66,alpha_quality=60,method=6,exact=True)
    size=512;im=np.dstack([rs(nr[...,:2]),rs(r)]);Image.fromarray((im*255+.5).astype('u1')).save(f'art/ground/{out}_n.webp',quality=76,method=6)
    print(out,rs(c).mean((0,1)).round(3),r.mean())
import os;os.makedirs('art/ground',exist_ok=True);os.makedirs('art/track',exist_ok=True)
go('asphalt','asphalt_pit_lane',(.118,.112,.104),.6,.9,con=1.25)
go('asphalt_worn','asphalt_02',(.150,.146,.138),.5,.8)
go('grass','withered_grass',(.33,.245,.125),1.2,.75,con=1.2)
go('gravel','grass_path_2',(.30,.255,.195),.75,.7)
go('rock','rock_face_03',(.25,.215,.17),.8,.5)
go('litter','forrest_ground_01',(.112,.118,.050),1.05,.6,con=1.15)
go('../track/asphalt','asphalt_track',(.120,.116,.110),.35,.8,con=.75,steep=3.5,tall=.17)
