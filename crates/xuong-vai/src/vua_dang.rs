//! Căn bộ đồ vào thân đích (VAI-2.3). Không đổi topology, không đổi thứ tự mảnh/đỉnh; `tam`, `uv`, `da`… giữ
//! nguyên, chỉ `dinh` đổi.
//!
//! Kho đồ đã bỏ thân người mặc gốc → chỉ dựa hộp bao + pháp tuyến (câu hỏi mở 2 của `05_toc_vai.md`):
//! 1. Hộp bao: biết chiều cao người mặc gốc (`ThamSoVua::cao_nguon`) → co giãn ĐỀU quanh gốc toạ độ (sàn, giữa
//!    hai chân — hệ glTF của kho và thân) theo tỉ lệ cao thân đích / cao gốc. Không biết → giữ nguyên cỡ.
//! 2. Co/nở theo pháp tuyến (`so_luot` lượt): mỗi đỉnh hỏi trường kc thân (d, n̂); lượng dời mong muốn dọc n̂:
//!    - mảnh Om (ôm): s0 = khoang − d (HAI CHIỀU: kéo vào hoặc đẩy ra tới khoảng hở), chỉ neo đỉnh có
//!      d ≤ `kc_om_max`; đỉnh xa hơn (dải, nơ thõng) không neo, nhận lượng dời của láng giềng;
//!    - mảnh Rong/Cung: s0 = max(0, khoang − d) (MỘT CHIỀU: chỉ nở, không bóp váy/giày vào thân).
//!    Trường s0 được làm trơn có neo (`vua_dang_tron`, bán kính `ban_kinh_tron` mét) trước khi dời: nếp gấp,
//!    cổ áo, viền (tần số cao của d) được giữ, phần "rộng chung" (tần số thấp) bị bỏ. Trường đều (áo trụ to
//!    đều) → dời đúng s0 ở mọi đỉnh.
//! 3. Đẩy chốt (`day_ao::day_ao_dem`, offset = khoang): đỉnh nào còn gần thân hơn khoang (do làm trơn, vùng
//!    lõm) được đẩy ra → xuyên max ≈ 0 ở tư thế nghỉ.
//! 4. Thoát khe (`thoat_khe`): đỉnh vẫn chưa đủ khoảng hở (khe hẹp hơn 2 × khoang — khe mông/đáy chậu: đẩy theo
//!    pháp tuyến dao động giữa hai vách) đi theo gradient trường kc làm trơn ở thang khoang → bắc cầu qua khe.
//! Trường kc nên là `KcHop` của lưới thân thật (hàn + vá lỗ + hợp khối: đúng dấu ở khối lồng như nhãn cầu);
//! `KcLuoi` trên lưới thô chỉ đúng với một lưới kín.
//! Đỉnh không hữu hạn hoặc có kc không hữu hạn: giữ nguyên, ĐẾM (`SoDoVuaManh::so_khong_huu_han`), không che.
//! Tuần tự, thứ tự cố định, không HashMap → lặp lại bit. Chi phí ≈ (so_luot + 2..5) truy vấn kc mỗi đỉnh +
//! O(cạnh × bước trơn).

use crate::bam_mat_than::ThanBam;
use crate::day_ao::day_ao_dem;
use crate::do_xuyen::do_xuyen_dem;
use crate::kieu::{BoDo, LoaiManh, Manh, SoDoXuyen, ThanMac, TruongKc, Vec3, KHOANG_HO};
use crate::mau_mat::{mau_mat, SoDoMau, ThamSoMau};
use crate::thoat_khe::{thoat_khe, SoThoatKhe};
use crate::vua_dang_chon::{cap_trung, ke_lan};
pub use crate::vua_dang_cu::mot_luot;
use crate::vua_dang_cu::co_no_cu;
use crate::vua_dang_so::{moi_khong_te_hon, ti_canh};
use crate::vua_dang_thoi::{thoi_dan, ThamSoThoi};
use crate::vua_dang_chon_tt::{vua_co_tu_the, UNG_VIEN};
use crate::vua_dang_tu_the::ThanXuong;
use crate::vua_dang_tron::KeDinh;
use crate::vua_dang_tt::{dan_tiep_tuyen, ThamSoTiepTuyen};
use xuong_va_cham::han_dinh::han_dinh;
use xuong_va_cham::kc_hop::KcHop;

/// Dung sai hàn đỉnh (m) khi dựng `KcHop` của thân.
pub const DUNG_SAI_HAN: f32 = 1e-6;

/// Tham số vừa dáng (mét).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoVua {
    /// Khoảng hở đích áo–thân.
    pub khoang: f32,
    /// Chiều cao người mặc gốc của bộ; Some → co giãn đều theo cao thân đích / cao gốc.
    pub cao_nguon: Option<f32>,
    /// Đỉnh mảnh Om xa thân hơn ngưỡng này không neo (lấp lượng dời từ láng giềng).
    pub kc_om_max: f32,
    /// Bán kính làm trơn lượng dời.
    pub ban_kinh_tron: f32,
    /// Trần số bước Jacobi mỗi lượt.
    pub buoc_tron_max: u32,
    /// Số lượt co/nở (lượt sau sửa sai số do cong của thân).
    pub so_luot: u32,
    /// Mảnh ôm: thử thêm thổi dần (`vua_dang_thoi`), giữ khi không tệ hơn đường cũ (`vua_manh`).
    pub thoi: bool,
    /// Mảnh ôm: đặt lại tư thế theo khung thân trước khi vừa (`vua_dang_tu_the`). Mặc định TẮT: đo 2026-12-12 găng
    /// do_chien về sát tay (trung vị |kc| 5,7 mm) nhưng áo thun/jean xấu đi (cạnh p99 1,36 → 2,09).
    pub tu_the: bool,
    /// Mảnh ôm: thử dàn đỉnh theo tiếp tuyến sau co/nở (`vua_dang_tt`), giữ khi không tệ hơn đường cũ. Mặc định TẮT:
    /// đo 2026-12-14 chỉ jean Top được nhận, da lộ jean 0,1181 → 0,1184 %, thủng nền 3 → 7 px, vừa dáng chậm ~1,3×.
    pub tiep_tuyen: bool,
}

impl Default for ThamSoVua {
    fn default() -> Self {
        ThamSoVua { khoang: KHOANG_HO, cao_nguon: None, kc_om_max: 0.08, ban_kinh_tron: 0.03, buoc_tron_max: 64, so_luot: 2, thoi: true, tu_the: false, tiep_tuyen: false }
    }
}

/// Số đo vừa dáng một mảnh.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoDoVuaManh {
    pub ten: String,
    pub loai: LoaiManh,
    pub so_dinh: u32,
    /// Kc có dấu trung bình tới thân trước (hình gốc, chưa co giãn) và sau vừa dáng (mm).
    pub kc_tb_truoc_mm: f32,
    pub kc_tb_sau_mm: f32,
    /// Số đỉnh bị đẩy chốt.
    pub so_day: u32,
    /// Thoát khe: số đỉnh phải đi theo gradient / số đỉnh vẫn kẹt.
    pub so_khe: u32,
    pub so_ket: u32,
    /// Đo xuyên sau vừa dáng (`do_xuyen_dem`, không mặt nạ ẩn).
    pub xuyen: SoDoXuyen,
    /// Số đỉnh không hữu hạn / có kc không hữu hạn (gốc).
    pub so_khong_huu_han: u32,
    /// Ràng buộc mẫu mặt (chỉ mảnh Om; mảnh khác mặc định).
    pub mau: SoDoMau,
    /// Số xương thân đã dùng để đặt lại tư thế mảnh (`vua_dang_tu_the`; 0 = giữ nguyên).
    pub so_xoay: u32,
    /// Mảnh Om lấy kết quả thổi dần (true) hay đường cũ (false).
    pub thoi: bool,
    /// Mảnh Om nhận kết quả dàn tiếp tuyến (`vua_dang_tt`).
    pub tiep_tuyen: bool,
}

/// Căn với trường kc dựng từ lưới thân (`KcHop`, hàn `DUNG_SAI_HAN`) và khoảng hở `KHOANG_HO`.
pub fn vua_dang(bo: &BoDo, than: &ThanMac) -> BoDo {
    let kc = KcHop::moi(than.dinh, than.tam, DUNG_SAI_HAN);
    vua_dang_voi(bo, than, &kc, KHOANG_HO)
}

/// Bản đủ tham số: trường kc thân cho sẵn, khoảng hở `khoang` (mét); tham số khác mặc định.
pub fn vua_dang_voi(bo: &BoDo, than: &ThanMac, than_kc: &dyn TruongKc, khoang: f32) -> BoDo {
    vua_dang_do(bo, than, than_kc, &ThamSoVua { khoang, ..Default::default() }).0
}

/// Tỉ lệ co giãn bước 1: cao thân (max y − min y của đỉnh hữu hạn) / `cao_nguon`; thiếu/không hợp lệ → 1.
pub fn ti_le_cao(than: &ThanMac, cao_nguon: Option<f32>) -> f32 {
    let Some(h0) = cao_nguon.filter(|h| h.is_finite() && *h > 0.0) else { return 1.0 };
    let (lo, hi) = than
        .dinh
        .iter()
        .filter(|p| p.is_finite())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p.y), b.max(p.y)));
    let h = hi - lo;
    if h.is_finite() && h > 0.0 { h / h0 } else { 1.0 }
}

/// Vừa dáng cả bộ, trả bộ mới + số đo mỗi mảnh (cùng thứ tự `bo.manh`).
pub fn vua_dang_do(bo: &BoDo, than: &ThanMac, than_kc: &dyn TruongKc, ts: &ThamSoVua) -> (BoDo, Vec<SoDoVuaManh>) {
    let s = ti_le_cao(than, ts.cao_nguon);
    let (hd, ht, anh_xa) = han_dinh(than.dinh, than.tam, DUNG_SAI_HAN);
    let tb = ThanBam::moi(&hd, &ht);
    let tx = (ts.tu_the && than.da.so_dinh() == than.dinh.len()).then(|| ThanXuong::moi(than, &tb, &anh_xa));
    let mut ra = bo.clone();
    let mut so = Vec::with_capacity(ra.manh.len());
    for m in &mut ra.manh {
        let (kc_truoc, hong) = kc_trung_binh(&m.dinh, than_kc);
        if s != 1.0 {
            for p in &mut m.dinh {
                *p *= s;
            }
        }
        // Mảnh ôm khi `tu_the`: chọn cách đặt tư thế theo luật "không giãn thêm" (`vua_dang_chon_tt`).
        let mut sd = match (&tx, m.loai) {
            (Some(tx), LoaiManh::Om) => vua_co_tu_the(m, &tb, tx, than_kc, ts, &UNG_VIEN).0,
            // Mảnh Cứng: mảnh rời dạng ống nở đều theo lát dọc trục thay vì đẩy từng đỉnh (`no_ong`).
            (_, LoaiManh::Cung) => crate::no_ong::vua_cung_ong(m, than.dinh, than_kc, &tb, ts),
            _ => vua_manh(m, than_kc, &tb, ts),
        };
        sd.kc_tb_truoc_mm = kc_truoc;
        sd.so_khong_huu_han = hong;
        so.push(sd);
    }
    (ra, so)
}

/// Bước 2 + 3 trên một mảnh (đã co giãn). `tb`: thân (đã hàn) để chọn tam giác liên tục (`vua_dang_chon`).
/// Mảnh Om khi `ts.thoi`: chạy CẢ đường cũ lẫn thổi dần (`vua_dang_thoi`), giữ thổi dần CHỈ khi nó không tệ hơn đường cũ
/// ở mọi chỉ số chất lượng (`vua_dang_so::moi_khong_te_hon`) — không chỉ số nào lùi.
pub fn vua_manh(m: &mut Manh, than_kc: &dyn TruongKc, tb: &ThanBam, ts: &ThamSoVua) -> SoDoVuaManh {
    let ke = KeDinh::moi(m.dinh.len(), &m.tam);
    let goc = m.dinh.clone();
    let kl = ke_lan(m.dinh.len(), &m.tam, &cap_trung(&m.dinh));
    let om = m.loai == LoaiManh::Om;
    let mut so_day = co_no_cu(&mut m.dinh, &goc, m.loai, &ke, &kl, tb, than_kc, ts);
    let (sd0, truoc_tt) = (so_day, (om && ts.tiep_tuyen).then(|| m.dinh.clone()));
    let (mut khe, mut mau, mut thoi) = hoan_tat(&mut m.dinh, &m.tam, &ke, than_kc, ts.khoang, om, &mut so_day);
    let mut tiep_tuyen = false;
    if let Some(mut tt) = truoc_tt {
        dan_tiep_tuyen(&mut tt, &goc, &m.tam, &ke, than_kc, ts.kc_om_max, &ThamSoTiepTuyen::default());
        let mut sd2 = sd0;
        let (k2, m2, _) = hoan_tat(&mut tt, &m.tam, &ke, than_kc, ts.khoang, om, &mut sd2);
        if moi_khong_te_hon(&tt, &m.dinh, &goc, &m.tam, than_kc) {
            m.dinh = tt;
            (so_day, khe, mau, tiep_tuyen) = (sd2, k2, m2, true);
        }
    }
    if om && ts.thoi {
        let mut moi = goc.clone();
        thoi_dan(&mut moi, &goc, &ke, than_kc, ts.khoang, &ThamSoThoi { kc_om_max: ts.kc_om_max, ..Default::default() });
        // Bước chốt chỉ làm cạnh giãn thêm: thổi dần mà cạnh đã tệ hơn kết quả cũ thì bỏ ngay (tiết kiệm thời gian).
        let (a, b) = (ti_canh(&moi, &goc, &m.tam), ti_canh(&m.dinh, &goc, &m.tam));
        let mut sd2 = 0;
        let thu = a.0 <= b.0 && a.1 <= b.1;
        let (k2, m2, _) = if thu { hoan_tat(&mut moi, &m.tam, &ke, than_kc, ts.khoang, om, &mut sd2) } else { (khe, mau, false) };
        if thu && moi_khong_te_hon(&moi, &m.dinh, &goc, &m.tam, than_kc) {
            m.dinh = moi;
            (so_day, khe, mau, thoi) = (sd2, k2, m2, true);
        }
    }
    SoDoVuaManh {
        ten: m.ten.clone(),
        loai: m.loai,
        so_dinh: m.dinh.len() as u32,
        kc_tb_sau_mm: kc_trung_binh(&m.dinh, than_kc).0,
        so_day,
        so_khe: khe.so_di,
        so_ket: khe.so_ket,
        xuyen: do_xuyen_dem(&m.dinh, than_kc, &[]),
        mau,
        thoi,
        tiep_tuyen,
        ..Default::default()
    }
}

/// Bước chốt chung: đẩy chốt theo kc gần nhất, thoát khe, (mảnh Om) ràng buộc mẫu mặt.
fn hoan_tat(dinh: &mut [Vec3], tam: &[[u32; 3]], ke: &KeDinh, kc: &dyn TruongKc, khoang: f32, om: bool, so_day: &mut u32)
    -> (SoThoatKhe, SoDoMau, bool) {
    *so_day += day_ao_dem(dinh, kc, khoang).so_day;
    let khe = thoat_khe(dinh, kc, khoang);
    let mau = if om { mau_mat(dinh, tam, ke, kc, khoang, &ThamSoMau::default()) } else { SoDoMau::default() };
    (khe, mau, false)
}

/// (Kc có dấu trung bình (mm) trên các đỉnh đo được, số đỉnh không đo được). Cộng f64 theo thứ tự.
/// Không có đỉnh đo được → NaN (không che: bảng in ra NaN).
pub fn kc_trung_binh(dinh: &[Vec3], kc: &dyn TruongKc) -> (f32, u32) {
    let (mut tong, mut dem, mut hong) = (0.0f64, 0u64, 0u32);
    for &p in dinh {
        let d = if p.is_finite() { kc.kc(p).0 } else { f32::NAN };
        if d.is_finite() {
            tong += d as f64;
            dem += 1;
        } else {
            hong += 1;
        }
    }
    let tb = if dem == 0 { f32::NAN } else { (tong / dem as f64 * 1000.0) as f32 };
    (tb, hong)
}
