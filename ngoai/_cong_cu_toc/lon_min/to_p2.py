"""python -I to_p2.py <tho> <ra.png> <hau_to> <hop x0,y0,x1,y1> <phong> <goc_nhin,...> <bien_the,...> <id,...>
To anh pha 2: hang = kieu x goc nhin, cot = bien the; cat dau+co+vai, phong `phong` lan (NEAREST, de dem diem anh)."""
import os
import sys

from PIL import Image, ImageDraw


def main(a):
    tho, ra, hau = a[1], a[2], a[3]
    hop = tuple(int(v) for v in a[4].split(","))
    k = int(a[5])
    gns, bts, ids = a[6].split(","), a[7].split(","), a[8].split(",")
    W, H = (hop[2] - hop[0]) * k, (hop[3] - hop[1]) * k
    hang = [(i, g) for i in ids for g in gns]
    to = Image.new("RGB", (W * len(bts), H * len(hang)), (30, 30, 30))
    d = ImageDraw.Draw(to)
    for r, (i, g) in enumerate(hang):
        for c, b in enumerate(bts):
            f = os.path.join(tho, "%s__%s__%s__%s.png" % (i, b, g, hau))
            x, y = c * W, r * H
            if os.path.exists(f):
                to.paste(Image.open(f).convert("RGB").crop(hop).resize((W, H), Image.NEAREST), (x, y))
            d.rectangle((x, y, x + W, y + 14), fill=(0, 0, 0))
            d.text((x + 3, y + 2), "%s | %s | %s" % (i[3:], b, g), fill=(255, 255, 0))
    to.save(ra)
    print(to.size)


if __name__ == "__main__":
    main(sys.argv)
