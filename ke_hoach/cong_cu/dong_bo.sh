#!/bin/bash
# Đồng bộ CHECKLIST với mọi biên bản trong xuong/kiem/bien_ban (kết luận đầu file = vòng mới nhất).
cd "$(dirname "$0")/../.." || exit 1
args=""; bc=""
for f in kiem/bien_ban/*.toml; do
  i=$(basename "$f" .toml); k=$(grep -m1 '^ket_luan' "$f" | cut -d'"' -f2)
  grep -q "^$i\b\|[|	 ]$i[|	 ]" ke_hoach/cong_cu/muc.txt || continue
  if grep -q "^bo_theo_loi_nguoi_dung" "$f"; then args="$args $i=bo"; elif [ "$k" = dat ]; then args="$args $i=xong"; else args="$args $i=truot"; fi
  bc="$bc --bao-cao $i=xuong/kiem/bien_ban/$i.toml"
done
PYTHONIOENCODING=utf-8 python ke_hoach/cong_cu/cap_nhat.py $args $bc | grep -E "trạng thái|LỖI|lỗi" | cut -c1-45 | tr '\n' ';'
echo; grep -m1 -A2 "trạng thái | xong" ke_hoach/CHECKLIST.md
