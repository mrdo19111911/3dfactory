import sys, os, json
from PIL import Image, ImageDraw
prev, outdir, dm = sys.argv[1], sys.argv[2], sys.argv[3]
fs = sorted(os.listdir(prev))
tri = {f"{e['pack']}__{e['name']}.png": e['ntri'] for e in json.load(open(dm))}
S = 256; cols = 3; per = 9
for t in range(0, len(fs), per):
    grp = fs[t:t+per]; rows = (len(grp)+cols-1)//cols
    sheet = Image.new('RGB', (cols*S, rows*(S+22)), (200,200,200)); d = ImageDraw.Draw(sheet)
    for i, f in enumerate(grp):
        im = Image.open(os.path.join(prev, f)).convert('RGBA'); im.thumbnail((S, S))
        bg = Image.new('RGBA', im.size, (200,200,200,255)); bg.alpha_composite(im)
        x, y = (i%cols)*S, (i//cols)*(S+22)
        sheet.paste(bg.convert('RGB'), (x, y+22))
        d.text((x+3, y+4), f"{f[:-4]} ({tri.get(f)}t)", fill=(0,0,0))
    sheet.save(os.path.join(outdir, f"to_{t//per+1}.png"))
    print(t//per+1, [Image.open(os.path.join(prev,f)).size for f in grp][:1])
