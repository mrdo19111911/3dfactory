"""python -I to_p4.py <tho> <ra.png> <hau_to> <x0,y0,x1,y1> <phong> <id,...> -- to anh pha 4: hang = kieu,
cot = goc nhin (Truoc/Ben/Sau) x (khong lop | lop soi); phong nguyen lan, NEAREST (o anh = diem anh that cua man)."""
import sys

from PIL import Image, ImageDraw

COT = [(g, c) for g in ("truoc", "ben", "sau") for c in ("that", "lop")]
NHAN = {"that": "khong lop", "lop": "lop soi", "truoc": "Truoc", "ben": "Ben", "sau": "Sau"}


def main(a):
    tho, ra, hau, hop, k, ids = a[1], a[2], a[3], tuple(int(v) for v in a[4].split(",")), int(a[5]), a[6].split(",")
    W, H, T, G = (hop[2] - hop[0]) * k, (hop[3] - hop[1]) * k, 14, 4
    to = Image.new("RGB", (len(COT) * (W + G), len(ids) * (H + T)), "white")
    d = ImageDraw.Draw(to)
    for r, i in enumerate(ids):
        for c, (g, b) in enumerate(COT):
            x, y = c * (W + G), r * (H + T)
            d.rectangle((x, y, x + W, y + T - 1), fill=(0, 0, 0) if b == "that" else (40, 0, 90))
            d.text((x + 3, y + 1), "%s | %s | %s | %s" % (i[3:], NHAN[g], NHAN[b], hau), fill=(255, 255, 0))
            f = "%s/%s__%s__%s__%s.png" % (tho, i, b, g, hau)
            to.paste(Image.open(f).convert("RGB").crop(hop).resize((W, H), Image.NEAREST), (x, y + T))
    to.save(ra)
    print(to.size)


if __name__ == "__main__":
    main(sys.argv)
