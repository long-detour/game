"""bark.py PHOTO OUT.webp: a bark's photograph as the game lays it over a trunk. Its average is taken out, as
the trunk has that in its model: a linear quarter here means "as it is"."""
import sys,numpy as np,cv2
from PIL import Image
a=(np.asarray(Image.open(sys.argv[1]).convert('RGB').resize((512,512),Image.LANCZOS),'f4')/255)**2.2
# no large blotches: they'd repeat up the trunk
p=np.pad(a,((128,128),(128,128),(0,0)),'wrap');low=cv2.GaussianBlur(p,(0,0),60)[128:-128,128:-128]
a=a/np.maximum(low,.01)*.25
# the eye takes the lichen's orange for a mistake
grey=a.mean(2,keepdims=True);a=grey+(a-grey)*.4
Image.fromarray((np.clip(a,0,1)**(1/2.2)*255+.5).astype('u1')).save(sys.argv[2],quality=72,method=6)
