//! Bảng giới hạn giải phẫu (ĐỘ) theo `TenVrm` — phủ đủ 55 xương VRM (bắt buộc + tuỳ chọn; ngón gộp theo đốt) và
//! hướng tham chiếu (gập/dạng) của từng xương mà `gioi_han` dùng để suy trục từ khung.
//!
//! **CHÉP TAY, CẦN ĐỐI CHIẾU.** Số liệu biên độ khớp người lớn khoẻ mạnh viết từ hiểu biết chung về các bảng thông
//! dụng, chưa so lại với văn bản gốc:
//! - Chi trên/dưới, cổ, thân: AAOS "Joint Motion: Method of Measuring and Recording" (1965) và Greene & Heckman,
//!   "The Clinical Measurement of Joint Motion" (AAOS 1994): vai gập 180/duỗi 60, dạng 180, xoay trong 70/ngoài 90;
//!   khuỷu 150; sấp/ngửa cẳng tay 80/80; cổ tay gập 80/duỗi 70, nghiêng quay 20/trụ 30; háng gập 120/duỗi 30,
//!   dạng 45/khép 30, xoay 45/45; gối 135; cổ chân gập mu 20 (bảng dùng 30, quyết định 2026-12-11)/gập gan 50, lật trong 35/ngoài 15; ngón cái chân duỗi
//!   70/gập 45; cổ gập/duỗi 45, nghiêng 45, xoay 60; thắt lưng–ngực gập 80, duỗi 25, nghiêng 35, xoay 45
//!   (chia cho spine/chest/upperChest).
//! - Ngón tay: AAOS — MCP gập 90 (duỗi quá ≤ 45, lấy 30), PIP 100, DIP 90/duỗi 10; ngón cái CMC dạng 70, MCP 50, IP 80/20.
//! - Xương đòn: nâng ≤ ~35–40, đưa trước/sau ~15–20, xoay dọc trục ~30–50 (Kapandji, "The Physiology of the Joints" t.1).
//! - Hàm (mở ~30° ứng độ há ~40–50 mm), mắt (±30 dọc, ±35 ngang): ước lượng thường dùng trong rig, không phải AAOS.
//!
//! Góc đo so với TƯ THẾ NGHỈ của khung (không phải tư thế trung tính giải phẫu) nên vai để rộng (dạng −90…140) để phủ
//! cả dáng T lẫn dáng A. Gốc `hips` không ràng buộc (±180). Số của bên TRÁI; bên phải là gương:
//! gập/dạng giữ nguyên, xoắn đổi (−max, −min) — vì góc xoắn đo theo quy tắc tay phải quanh hướng xương thế giới.
//! Bên trái: xoắn dương = xoay trong (cánh tay, đùi), = lật ngoài (bàn chân).

use crate::kieu::{GioiHanKhop, TenVrm};

/// Hướng tham chiếu thế giới để suy trục gập/dạng (xem `gioi_han`). `ben` = +1 trái/giữa, −1 phải.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuongTc {
    /// +TRUOC.
    Truoc,
    /// −TRUOC.
    Sau,
    /// +LEN.
    Len,
    /// −LEN.
    Xuong,
    /// ben·TRAI (ra ngoài; xương giữa: sang trái).
    Ngoai,
    /// ben·TRAI + LEN (ra ngoài và lên): dạng cánh tay xác định được cả ở dáng T, dáng A lẫn buông thẳng.
    NgoaiLen,
    /// Lòng bàn tay: ben·(d × TRUOC) (như `nam_tay` Python).
    LongBan,
    /// Hướng gập ngón cái: lòng bàn tay − 0,6·TRUOC (như `nam_tay`).
    NgonCai,
}

/// Một dòng bảng: (xoắn, gập, dạng) độ + (hướng gập chính, dự phòng, hướng dạng).
type Dong = ((f64, f64), (f64, f64), (f64, f64), HuongTc, HuongTc, HuongTc);

/// Dòng bảng của xương `t` (bên phải suy từ bên trái). Mọi xương VRM đều có.
fn dong(t: TenVrm) -> Dong {
    use HuongTc::*;
    use TenVrm::*;
    // Bên phải (kể cả mắt phải) = gương bên trái: xoắn đổi (−max, −min), gập/dạng giữ.
    if t.ben() == Some(crate::kieu::Ben::Phai) {
        let (x, g, d, f, f2, l) = dong(t.doi_ben());
        return ((-x.1, -x.0), g, d, f, f2, l);
    }
    // Khối bên trái bắt đầu ở 9; k = vị trí trong khối (xem `ten_vrm.rs`).
    let i = t as usize;
    match t {
        Hips => ((-180.0, 180.0), (-180.0, 180.0), (-180.0, 180.0), Truoc, Len, Ngoai),
        Spine => ((-30.0, 30.0), (-25.0, 45.0), (-25.0, 25.0), Truoc, Len, Ngoai),
        Chest => ((-25.0, 25.0), (-20.0, 35.0), (-20.0, 20.0), Truoc, Len, Ngoai),
        UpperChest => ((-20.0, 20.0), (-15.0, 25.0), (-15.0, 15.0), Truoc, Len, Ngoai),
        Neck => ((-50.0, 50.0), (-40.0, 40.0), (-35.0, 35.0), Truoc, Len, Ngoai),
        Head => ((-30.0, 30.0), (-25.0, 25.0), (-15.0, 15.0), Truoc, Len, Ngoai),
        Jaw => ((-5.0, 5.0), (-5.0, 30.0), (-10.0, 10.0), Xuong, Sau, Ngoai),
        LeftEye => ((-5.0, 5.0), (-30.0, 30.0), (-35.0, 35.0), Len, Truoc, Ngoai),
        _ => dong_ben(i - 9),
    }
}

/// Dòng bảng bên TRÁI theo vị trí `k` trong khối 23 xương một bên.
fn dong_ben(k: usize) -> Dong {
    use HuongTc::*;
    match k {
        0 => ((-45.0, 45.0), (-10.0, 40.0), (-20.0, 20.0), Len, Truoc, Truoc), // xương đòn: gập = nâng, dạng = đưa trước
        1 => ((-90.0, 70.0), (-60.0, 170.0), (-90.0, 140.0), Truoc, Len, NgoaiLen), // cánh tay
        2 => ((-80.0, 80.0), (-5.0, 150.0), (-5.0, 5.0), Truoc, Len, NgoaiLen),    // khuỷu (bản lề) + sấp/ngửa
        // cổ tay; xoắn: rig đặt sấp/ngửa ở Hand. Xoắn ±90° (quyết định người dùng 2026-12-11, DONG-1.4 câu 1a):
        // bài thu_bien_do Python vặn 89,96°, vẫn trong tầm sấp/ngửa cẳng tay 80/80 (AAOS) cộng phần cổ tay.
        3 => ((-90.0, 90.0), (-70.0, 80.0), (-30.0, 20.0), LongBan, Truoc, Truoc),
        4 => ((-45.0, 45.0), (-30.0, 120.0), (-30.0, 45.0), Truoc, Len, Ngoai), // háng
        5 => ((-20.0, 20.0), (-5.0, 140.0), (-5.0, 5.0), Sau, Len, Ngoai),      // gối (bản lề)
        // cổ chân; gập mu 20° → 30° (quyết định người dùng qua điều phối, 2026-12-11): đi bộ Python cần ~24,7°.
        6 => ((-35.0, 15.0), (-50.0, 30.0), (-15.0, 15.0), Len, Truoc, Ngoai),
        7 => ((-10.0, 10.0), (-45.0, 70.0), (-10.0, 10.0), Len, Truoc, Ngoai),  // ngón chân
        8 => ((-30.0, 30.0), (-20.0, 50.0), (-40.0, 40.0), NgonCai, LongBan, Len), // ngón cái CMC
        9 => ((-15.0, 15.0), (-10.0, 60.0), (-15.0, 15.0), NgonCai, LongBan, Len), // ngón cái MCP
        10 => ((-10.0, 10.0), (-20.0, 80.0), (-10.0, 10.0), NgonCai, LongBan, Len), // ngón cái IP
        _ => match (k - 11) % 3 {
            0 => ((-10.0, 10.0), (-30.0, 90.0), (-20.0, 20.0), LongBan, Truoc, Truoc), // MCP
            1 => ((-5.0, 5.0), (-5.0, 100.0), (-5.0, 5.0), LongBan, Truoc, Truoc),     // PIP
            _ => ((-5.0, 5.0), (-10.0, 90.0), (-5.0, 5.0), LongBan, Truoc, Truoc),     // DIP
        },
    }
}

/// Cờ dữ liệu: khớp BẢN LỀ (một bậc gập, dạng ±5°) — bên TRÁI; bên phải suy bằng gương. Chỉ nhánh đo
/// `CachDoBanLe::HinhHoc` (DONG-8.1, mặc định bật từ 2026-12-12) dùng cờ này.
const BAN_LE: [TenVrm; 2] = [TenVrm::LeftLowerArm, TenVrm::LeftLowerLeg];

/// Xương `t` có phải khớp bản lề (khuỷu, gối) không.
pub fn la_ban_le(t: TenVrm) -> bool {
    let t = if t.ben() == Some(crate::kieu::Ben::Phai) { t.doi_ben() } else { t };
    BAN_LE.contains(&t)
}

/// Hướng tham chiếu của xương `t`: (gập chính, gập dự phòng khi hướng xương gần song song, dạng).
pub fn huong_tham_chieu(t: TenVrm) -> (HuongTc, HuongTc, HuongTc) {
    let (_, _, _, f, f2, l) = dong(t);
    (f, f2, l)
}

/// Toàn bộ bảng giới hạn (55 xương, thứ tự bảng VRM).
pub fn bang_gioi_han() -> Vec<GioiHanKhop> {
    TenVrm::TAT_CA.iter().filter_map(|t| tra_gioi_han(*t)).collect()
}

/// Giới hạn của một xương; không có trong bảng → None (hiện mọi xương VRM đều có).
pub fn tra_gioi_han(t: TenVrm) -> Option<GioiHanKhop> {
    let (xoan, gap, dang, ..) = dong(t);
    Some(GioiHanKhop { ten: t, xoan, gap, dang })
}
