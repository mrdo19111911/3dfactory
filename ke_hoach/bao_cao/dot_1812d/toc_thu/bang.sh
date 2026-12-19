#!/bin/bash
# bang.sh <log...>: tổng xuyên + sâu nhất từng kiểu (tĩnh/cúi, đi bộ, chạy) + số ca > 10 mm
for f in "$@"; do
 echo "== $f $(grep -c 'test result' $f)"
 grep -E "^(white|volum|sinh)\S+ +\S+ +[0-9]" $f | awk '{k=substr($1,1,12); t=$2; sub(/#.*/,"",t); if(t!="di_bo"&&t!="chay")t="tinh"; s[k" "t]+=$3; if($4>m[k" "t])m[k" "t]=$4; tong+=$3; if($4>mx)mx=$4; if($4>10)n10++} END{for(x in s) if(s[x]>0) printf "  %-24s %4d / %5.1f\n",x,s[x],m[x]; printf "  TONG %d  sau nhat %.1f  ca>10mm %d\n",tong,mx,n10}' | sort
done
