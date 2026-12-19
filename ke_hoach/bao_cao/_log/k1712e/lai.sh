cd /d/single-person-v4/xuong
L=ke_hoach/bao_cao/_log/k1712e
c() { n=$1; shift; echo "== $n $(wmic cpu get loadpercentage | tr -d '\r\n ')" >> $L/lai.log; "$@" > $L/lai_$n.log 2>&1; echo "rc=$? $n" >> $L/lai.log; }
c da19 cargo test --offline -p xuong-da --release --test song_song -- --include-ignored
c gd32 cargo test --offline -p xuong-bang --release --test tao_than --test kiem_gd_3_2
c vai19 cargo test --offline -p xuong-pbd --release --test buoc -- --ignored toc_do_luoi_5k
c vai32 cargo test --offline -p xuong-vai --release --test proxy --test proxy_ca_kiem -- --include-ignored
c vai27 cargo test --offline -p xuong-vai --release --test day_ao -- --include-ignored
c tre cargo test --offline --release -p xuong-app --test tre
c khoanh cargo test --offline --release -p xuong-ve --test kho_anh
echo XONG >> $L/lai.log
