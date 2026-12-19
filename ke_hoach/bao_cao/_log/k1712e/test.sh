cd /d/single-person-v4/xuong
L=ke_hoach/bao_cao/_log/k1712e
for c in xuong-ve xuong-bang xuong-app; do
  cargo test --offline --release -p $c --no-fail-fast > $L/test_$c.log 2>&1
done
cargo test --offline -p xuong-vai --release --test day_ao -- --include-ignored > $L/vai27.log 2>&1
echo XONG > $L/test_xong
