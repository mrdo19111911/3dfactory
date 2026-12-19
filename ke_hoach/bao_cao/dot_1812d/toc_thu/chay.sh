#!/bin/bash
# chay.sh <ten> [env...]: đo toc_xuyen_than với biến môi trường cho trước; log vào toc_thu/<ten>.log
cd /d/single-person-v4/xuong
ten=$1; shift
while [ "$(tasklist | grep -i -c cargo.exe)" -ge 2 ]; do sleep 30; done
env "$@" cargo test --offline --profile thu -p xuong-app --test toc_xuyen_than -- --include-ignored --nocapture > ke_hoach/bao_cao/dot_1812d/toc_thu/$ten.log 2>&1
echo "xong $ten"
