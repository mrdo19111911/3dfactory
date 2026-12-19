"""python -I ghep_to.py <thu_muc_tho> <ra.png> <hop x0,y0,x1,y1> <hau_to> <id,...> <phep,...> -- ghep to anh (hang = kieu, cot = phep),
cat chi dau + co + bo vai, nhan chu KHONG dau tren o."""
import os
import sys

from PIL import Image, ImageDraw


def main(tho, ra, hop, hau, ids, pheps, co=None):
    x0, y0, x1, y1 = hop
    W, H = x1 - x0, y1 - y0
    to = Image.new("RGB", (W * len(pheps), H * len(ids)), (30, 30, 30))
    d = ImageDraw.Draw(to)
    for r, i in enumerate(ids):
        for c, p in enumerate(pheps):
            f = os.path.join(tho, "%s__%s__%s.png" % (i, p, hau))
            x, y = c * W, r * H
            if os.path.exists(f):
                to.paste(Image.open(f).convert("RGB").crop(hop), (x, y))
            d.rectangle((x, y, x + W, y + 20), fill=(0, 0, 0))
            d.text((x + 4, y + 4), "%s | %s" % (i[3:], p), fill=(255, 255, 0))
    to.save(ra)
    print(to.size)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], a[2], tuple(int(v) for v in a[3].split(",")), a[4], a[5].split(","), a[6].split(","))
