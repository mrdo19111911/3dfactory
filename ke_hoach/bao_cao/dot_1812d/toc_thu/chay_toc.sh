#!/bin/bash
# chay_toc.sh <ten> [env...]: cả bộ xuong-toc + day_toc_that (gồm bài #[ignore] đo ms) với env cho trước
cd /d/single-person-v4/xuong
ten=$1; shift
while [ "$(tasklist | grep -i -c cargo.exe)" -ge 2 ]; do sleep 30; done
env "$@" cargo test --offline --profile thu -p xuong-toc > ke_hoach/bao_cao/dot_1812d/toc_thu/toc_$ten.log 2>&1
while [ "$(tasklist | grep -i -c cargo.exe)" -ge 2 ]; do sleep 30; done
env "$@" cargo test --offline --profile thu -p xuong-toc --test day_toc_that -- --include-ignored --nocapture --test-threads 1 > ke_hoach/bao_cao/dot_1812d/toc_thu/toc_${ten}_that.log 2>&1
echo "xong $ten"
