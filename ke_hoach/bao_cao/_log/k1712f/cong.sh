cd /d/single-person-v4/xuong
L=ke_hoach/bao_cao/_log/k1712f
python kiem/cong_tong.py --tang nhanh --ra $L/ra_tong > $L/cong_nhanh.log 2>&1; echo "rc=$?" >> $L/cong_nhanh.log
timeout 400 bash ke_hoach/cong_cu/dong_bo.sh > $L/dong_bo.log 2>&1; echo "rc=$?" >> $L/dong_bo.log
echo XONG > $L/cong_xong
