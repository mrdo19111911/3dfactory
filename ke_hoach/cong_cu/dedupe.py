import sys
p = sys.argv[1]
seen = set(); out = []
for l in open(p, encoding='utf-8'):
    i = l.split('|')[0]
    if i in seen:
        continue
    seen.add(i); out.append(l)
open(p, 'w', encoding='utf-8', newline='\n').writelines(out)
print(len(out))
