//! Cầu "phồng" dọc đùi cho lò xo váy (VAI-3.4 vòng 3). Thêm vào nhóm collider chân, mỗi đùi (viên nang của
//! LeftUpperLeg/RightUpperLeg) `SO_CAU` cầu đặt dọc trục xương ở t = k/`SO_CAU` (k = 1..), bán kính
//! = min(r đùi + `PHONG_MAX`, khoảng hở LÚC NGHỈ từ tâm cầu tới đoạn chuỗi (mẫu `mau_doan`) − r_chạm khớp − hở).
//!
//! Vì sao: đo trên thân giả, squat 100° — chuỗi nằm trên đùi ở thế cân bằng không bền, trượt NGANG khỏi đỉnh
//! đùi; chuỗi kề trượt vào khe giữa hai chân; da nội suy 50/50 giữa hai chuỗi tách nhau cắt gốc đùi 19 mm.
//! Phồng đều 5 cm (cũ) gỡ được trên thân giả nhưng chạm váy lúc nghỉ ở gốc đùi (váy thật lệch 145–320 mm).
//! Cầu ở đây chặn theo khoảng hở lúc nghỉ → không cầu nào chạm chuỗi lúc nghỉ (váy nghỉ giữ dáng); chỉ phồng
//! được ở thân đùi, nơi váy loe xa đùi; khi đùi gập lên, các cầu này nâng cả mảng váy cách xa đùi thật.
//!
//! TRẠNG THÁI: CHƯA nối vào `vay_lo_xo` (thử nghiệm, 2026-12-12). Đo thân giả, vượt thân neo max (mm) 12/16
//! chuỗi squat/ngồi: gốc 19,0/18,8 · 45,7/33,5; + cầu 18,0/29,9 · 0/28,8; + cầu, bỏ kéo chuỗi về đùi
//! 13,3/11,1 · 0/20,3. Chưa đạt 5 mm vì vùng hỏng ở GỐC đùi, nơi khoảng hở lúc nghỉ ≈ 0 nên cầu không phồng
//! được; thêm cầu cũng phá kiểm "4 viên nang chân" của test.

/// Phồng tối đa so với bán kính đùi (m).
pub const PHONG_MAX: f32 = 0.05;
/// Số cầu mỗi đùi.
pub const SO_CAU: usize = 4;
