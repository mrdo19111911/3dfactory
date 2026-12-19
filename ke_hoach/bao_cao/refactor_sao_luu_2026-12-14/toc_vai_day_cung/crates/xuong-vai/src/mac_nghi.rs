//! Mặc bộ đồ lên thân ở dáng nghỉ (app và test `tests/chung_that/phien.rs::vua_bo` dùng chung đường này):
//! co theo chiều cao + dời cứng CẢ BỘ (`can_cung`) → phân loại mảnh → dời giày về bàn chân (`can_giay`) → lọc mảnh
//! hỏng → vừa dáng (đẩy áo khỏi thân, `tu_the` bật). Căn trước phân loại vì mảnh lệch cả khối bị xếp Rong/Cung và
//! vừa dáng không bao giờ kéo Rong/Cung vào (`ke_hoach/bao_cao/chan_doan_lech_ao_2026-12-15.md`). Mọi độ dời in ra
//! stderr (không dời im lặng).

use crate::can_cung::can_ca_bo;
use crate::can_giay::can_giay;
use crate::day_cung_nghi::day_cung_nghi;
use crate::chuyen_trong_so::thu_chuyen_trong_so;
use crate::kiem_dau_vao::loc_manh_hong;
use crate::kieu::{BoDo, ThanMac, TruongKc};
use crate::phan_loai_manh::phan_loai_bo;
use crate::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

/// `bo` đã nạp, `than` + `kc` = thân ở dáng nghỉ và trường khoảng cách của nó, `cao` = cao người mặc gốc (mét, nếu biết).
/// Trả (bộ đã vừa dáng, danh sách (tên mảnh, độ lệch) của mảnh hỏng bị loại).
pub fn mac_nghi(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>) {
    let san = than.dinh.iter().filter(|p| p.is_finite()).map(|p| p.y).fold(f32::INFINITY, f32::min);
    let c = can_ca_bo(&mut bo, ti_le_cao(than, cao), san, kc);
    eprintln!(
        "CĂN CỨNG [{}]: co {:.4}, dời cả bộ ({:.1}, {:.1}, {:.1}) cm{}",
        bo.ten, c.ti_le, c.doi.x * 100.0, c.doi.y * 100.0, c.doi.z * 100.0, if c.khoa_y { ", khoá y (chạm sàn)" } else { "" }
    );
    for ten in &c.giu {
        eprintln!("CĂN CỨNG [{}] mảnh '{ten}': giữ nguyên chỗ (gần thân hơn khi không dời)", bo.ten);
    }
    phan_loai_bo(&mut bo, than, kc, &[]);
    for (ten, n, d) in can_giay(&mut bo, than.dinh) {
        eprintln!("CĂN GIÀY [{}] {ten} ({n} đỉnh): dời ({:.1}, {:.1}, {:.1}) cm về bàn chân", bo.ten, d.x * 100.0, d.y * 100.0, d.z * 100.0);
    }
    // Kiểm đầu vào (một chỗ duy nhất): mảnh ôm không nằm trên thân bị loại + báo, không vừa dáng/mô phỏng. Đã co ở trên.
    let (bo, manh_hong) = loc_manh_hong(&bo, kc, 1.0);
    let (mut moi, _) = vua_dang_do(&bo, than, kc, &ThamSoVua { tu_the: true, ..Default::default() });
    // Luật chung theo loại: mảnh Cứng còn xuyên thân ở dáng nghỉ thì dời cứng cả mảnh ra (`day_cung_nghi`).
    for b in day_cung_nghi(&mut moi, kc) {
        let (ten, d) = (&moi.ten, b.doi * 1000.0);
        eprintln!("ĐẨY CỨNG [{ten}] mảnh '{}': dời ({:.1}, {:.1}, {:.1}) mm, xuyên {} → {} đỉnh{}", b.ten, d.x, d.y, d.z, b.truoc, b.sau,
            if b.sau > 0 { " (CẢNH BÁO: dời cứng không hết xuyên)" } else { "" });
    }
    (moi, manh_hong)
}

/// Như `mac_nghi` rồi gắn `manh.da = Some(..)` cho MỌI mảnh (chuyển trọng số từ da thân, tham số mặc định của
/// `thu_chuyen_trong_so`, trên lưới đã vừa dáng). Mảnh chuyển lỗi → `da = None` + in tên mảnh ra stderr, không panic.
/// Tách khỏi `mac_nghi` để các đường cũ (test chung_that…) không tốn thêm thời gian và không đổi `BoDo` trả về.
pub fn mac_nghi_co_da(bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>) {
    let (mut moi, hong) = mac_nghi(bo, than, kc, cao);
    for m in &mut moi.manh {
        m.da = match thu_chuyen_trong_so(m, than) {
            Ok(k) => Some(k.da),
            Err(e) => {
                eprintln!("MẶC NGHỈ CÓ DA [{}] mảnh '{}': chuyển trọng số lỗi ({e}) → da = None", moi.ten, m.ten);
                None
            }
        };
    }
    (moi, hong)
}
