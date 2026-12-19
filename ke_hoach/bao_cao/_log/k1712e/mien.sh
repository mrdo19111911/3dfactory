cd /d/single-person-v4/xuong
L=ke_hoach/bao_cao/_log/k1712e
python kiem/cong_tong.py --tang nhanh --mien xem --ra $L/ra_xem > $L/cong_xem.log 2>&1
python kiem/cong_tong.py --tang nhanh --mien xuat --ra $L/ra_xuat > $L/cong_xuat.log 2>&1
timeout 400 bash ke_hoach/cong_cu/dong_bo.sh > $L/dong_bo.log 2>&1; echo "rc=$?" >> $L/dong_bo.log
echo XONG > $L/mien_xong
