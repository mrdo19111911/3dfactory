# Da trái/phải của đồ chiến khi đi bộ (luợt 6, 2026-12-16)

Kết luận: da ĐÚNG bên ở cả hai chân. Chân xa mất quần/giày là lỗi vẽ phía app (miền Xem), không phải lỗi vải. Không sửa da.

Đo: tests/chan_doan_da_trai_phai.rs (`--ignored`), thân Antonia, `mac_nghi_co_da` + `AoNhanh::moi`; đi bộ = thigh.L +30°, thigh.R -30° quanh x thế giới. Log: _thu/vai/lech_ao/luot6_{truoc,sau,damanh,giu}.log.

| bộ/mảnh (chân) | đỉnh | sai bên | xương Cứng | nghỉ p50/p95 cm | đi bộ p50/p95 cm | >5cm |
|---|---|---|---|---|---|---|
| do_chien stocking x>0 | 787 | 0 | Ôm | 0.5/0.6 | 0.5/0.6 | 7 |
| do_chien stocking x<0 | 780 | 0 | Ôm | 0.5/0.6 | 0.5/1.2 | 12 |
| do_chien boots(Object_19) x>0 | 144 | 0 | foot.L | 1.6/3.6 | 1.6/3.6 | 0 |
| do_chien boots(Object_19) x<0 | 144 | 0 | foot.R | 1.7/4.5 | 1.7/4.5 | 3 |
| do_chien Object_40 (chỉ x<0) | 169 | 0 | Ôm | 0.6/0.9 | 0.6/6.9 | 21 |
| do_chien Object_16, Object_17 (chỉ x<0) | 185, 36 | 0 | Ôm; thigh.R | | | 0 |
| bo_cong_so giày x>0 / x<0 | 3271 / 2506 | 0 / 0 | shin.L / shin.R | 4.2/6.8 ; 5.4/9.4 | như nghỉ | |

Ủng trái/phải KHÔNG bị gán chung một xương (foot.L/foot.R, shin.L/shin.R). Dùng `manh.da` thay da Cứng cho mảnh Cứng: số y hệt.
Sai bên chỉ có ở mảnh Rộng (váy: 2/14 và 2/50 đỉnh), không liên quan. Ảnh: _thu/vai/lech_ao/anh/luot6/do_chien_{truoc,sau}_dibo.png (hai bên +x và -x, tô đặc hai mặt): cả hai chân đều có quần tất và ủng bám đúng chân.

Chuyển miền Xem: app (ung_dung_ao_song.rs) chỉ ghi đè mảnh `ghi_de()` và "mảnh khác giữ LBS" bằng `manh.da`; không đọc `AoNhanh.cach` (da Cứng). Nên kiểm cách app vẽ/cull/sắp thứ tự mảnh phía chân xa.

Việc 3: `mac_nghi` ghép nhóm đỉnh trùng theo chỉ số mảnh (`han_trung::chi_so_sot` + test hai mảnh trùng tên). mac_ba_bo_giu_manh: 3 bộ 100 % đỉnh/mảnh, tách 0.
