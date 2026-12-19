import numpy as np
from PIL import Image
im = np.asarray(Image.open('D:/single-person-v4/xuong/_log/dot_1812i/anh_g10/sau/culturalibre_hair_18_S.png').convert('RGB')).astype(float)/255
lin = lambda x: np.where(x <= 0.04045, x/12.92, ((x+0.055)/1.055)**2.4)
L = (lin(im)*[0.2126,0.7152,0.0722]).sum(2)
c = L[250:650,150:600]
patch = c[230:300,130:290]; above = c[0:90,100:350]; side=c[120:330,350:440]
for n,x in (('patch',patch),('above',above),('side',side),('hair box all',L[250:650,100:650])):
    print(n, 'p10 %.3f p50 %.3f p90 %.3f'%tuple(np.percentile(x,[10,50,90])))
