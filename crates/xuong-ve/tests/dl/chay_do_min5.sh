#!/bin/bash
# XEM-8.1: mỗi "lần chạy thật" = 5 lượt 10 s; mỗi kiểu 2 lần => 10 lượt vsync rồi 10 lượt không vsync.
# Chạy trong thư mục xuong:  bash crates/xuong-ve/tests/dl/chay_do_min5.sh   (ghi đè do_min5.txt)
cd "$(dirname "$0")/../../../.."
L=crates/xuong-ve/tests/dl/do_min5.txt
echo "tai luc bat dau: $(tasklist | grep -ciE 'cargo|rustc') tien trinh cargo/rustc" > $L
for kieu in vsync khong_vsync; do
  for i in $(seq 1 10); do
    echo "== luot $i $(echo $kieu | tr _ ' ')" >> $L
    if [ $kieu = vsync ]; then X=""; else X="XUONG_XEM_KHONG_VSYNC=1"; fi
    env XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_THOAT_SAU=10 $X cargo test --release -p xuong-ve --offline --test do_khung -- --nocapture >> $L 2>&1
    echo "tai: $(tasklist | grep -ciE 'cargo|rustc')" >> $L
  done
done
echo done >> $L
