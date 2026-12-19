# Luật đẩy/nở mảnh Cứng ở dáng nghỉ (ĐÃ BỎ, 2026-12-15)

Luật: cuối `mac_nghi`, mảnh loại Cứng còn đỉnh xuyên thân (kc < 0) thì (a) tịnh tiến cả mảnh theo pháp tuyến trung bình
của các đỉnh xuyên (lặp, chỉ nhận bước giảm số đỉnh xuyên), không đủ thì (b) nở đều quanh tâm hộp bao. Trần dời `NGUONG_XA_THAN`.

Thử trên mũ `vay_xanh_mu` Object_29 (32 đỉnh xuyên, sâu 5,46 mm):
- tịnh tiến: 32 → 741 đỉnh xuyên (đỉnh khác của mũ cắm vào đầu), chia đôi bước cũng không giảm;
- nở ~10 % (x1,098): 32 → 30 đỉnh, nhưng lệch cả bộ 34,8/331,5 → 42,3/338,9 mm (xấu đi).
Hai bộ kia (`do_chien`, `bo_cong_so`) không có mảnh Cứng nào xuyên, không bị đụng.

Lý do bỏ: không sửa được ca thật nào, lại có ngưỡng tự đặt.
GIỚI HẠN ĐÃ BIẾT: mũ cắm đầu 5,5 mm (32 đỉnh) ở bộ `vay_xanh_mu`, không sửa lưới.

File: `day_cung_nghi.rs` (src), `day_cung_nghi_test.rs` (tests/day_cung_nghi.rs).
