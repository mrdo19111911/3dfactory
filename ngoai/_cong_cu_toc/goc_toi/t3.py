import numpy as np
from PIL import Image
im = Image.open('D:/single-person-v4/xuong/_log/dot_1812i/anh_g10/sau/culturalibre_hair_18_S.png').convert('RGB')
im.crop((150,250,600,650)).save('D:/single-person-v4/xuong/_log/dot_1812i/goc_toi/crop_h18_sau.png')
