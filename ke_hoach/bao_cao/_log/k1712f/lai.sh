cd /d/single-person-v4/xuong
L=ke_hoach/bao_cao/_log/k1712f
c() { n=$1; shift; echo "== $n cpu $(wmic cpu get loadpercentage | tr -d '\r\n ')" >> $L/lai.log; "$@" > $L/lai_$n.log 2>&1; echo "rc=$? $n" >> $L/lai.log; }
python kiem/cong_tong.py --tang nhanh --mien xem --ra $L/ra_xem > $L/cong_xem.log 2>&1; echo "rc=$? xem" >> $L/lai.log
python kiem/cong_tong.py --tang nhanh --mien xuat --ra $L/ra_xuat > $L/cong_xuat.log 2>&1; echo "rc=$? xuat" >> $L/lai.log
c da19 cargo test --offline -p xuong-da --release --test song_song -- --include-ignored
c gd32 cargo test --offline -p xuong-bang --release --test tao_than --test kiem_gd_3_2
c vai27 cargo test --offline -p xuong-vai --release --test day_ao -- --include-ignored
echo XONG > $L/lai_xong
