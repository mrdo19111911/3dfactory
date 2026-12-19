//! Đường ống đầu-cuối bộ đồ trên thân A thật, 6 tư thế (chung cho VAI-3.5, VAI-3.6 và bộ chuẩn `ba_bo`). Một bộ =
//! `phien::chay_nhieu` với một phần tử (cùng một đường ống cho mọi test).

use super::phien::{chay_nhieu, VaoBo};
use super::{SoBo, SoManh, SoTuThe};
use super::tu_the::{nghi, sau_tu_the};
use crate::chung_vua::nap_than_a;
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_kieu::kieu::{NhanVat, TuThe};
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::kieu::BoDo;
use xuong_vai::than_khung::ThanKhung;

/// Khung chuyển + lắng mỗi tư thế: mảnh ôm (đẩy nhanh) và mảnh rộng (XPBD, 60 Hz: 0,5 s + 0,5 s).
pub const OM_CHUYEN: usize = 10;
pub const OM_LANG: usize = 2;
pub const RONG_CHUYEN: usize = 30;
pub const RONG_LANG: usize = 30;

/// Thân A + 6 tư thế + trường kc nghỉ `KcHop` (đúng dấu ở khối lồng) + thân khung đẩy áo dựng ở nghỉ (`tk`,
/// sao chép cho mỗi tư thế) — dựng một lần cho cả kho.
pub struct ThanThat {
    pub nv: NhanVat,
    pub tu_the: Vec<(String, TuThe)>,
    pub nghi: TuThe,
    pub kc: KcHop,
    pub tk: ThanKhung,
}

impl ThanThat {
    /// None khi thiếu tệp nguồn thân A.
    pub fn nap() -> Option<ThanThat> {
        let nv = nap_than_a()?;
        let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
        let tk = ThanKhung::moi(&nv.dinh, &nv.tam);
        let (tu_the, nghi) = (sau_tu_the(&nv), nghi(&nv));
        Some(ThanThat { nv, tu_the, nghi, kc, tk })
    }
}

/// Chạy một bộ qua phân loại → vừa dáng → da/ghim → mô phỏng/đẩy → đo, 6 tư thế. `cao` = cao người mặc gốc.
pub fn chay_bo(t: &ThanThat, bo_nap: BoDo, glb: &str, cao: Option<f32>) -> SoBo {
    chay_nhieu(t, vec![VaoBo { bo: bo_nap, glb: glb.into(), cao }]).pop().expect("một bộ")
}

/// Gộp số đo các mảnh của một tư thế vào `kq`.
pub fn gop_tu_the(kq: &mut SoBo, ten: &str, dau: bool, so: &[(String, SoManh)], ms_tong: &mut f64, h: &mut u64) {
    let mut t = SoTuThe { ten: ten.into(), ..Default::default() };
    for (tm, s) in so {
        if dau {
            kq.so_dinh += s.so_dinh;
        }
        if let Some(l) = &s.loi {
            kq.ly_do.push(format!("{ten}/{tm}: {l}"));
        }
        t.dinh_xuyen += s.dinh_xuyen;
        t.xuyen_max_mm = t.xuyen_max_mm.max(s.xuyen_max_mm);
        t.gian = t.gian.max(s.gian);
        t.phu.gop(&s.phu);
        kq.khong_huu_han += s.khong_huu_han;
        *ms_tong += s.ms / s.khung.max(1) as f64 / 6.0;
        *h = h.rotate_left(7) ^ s.bam;
    }
    kq.dinh_xuyen = kq.dinh_xuyen.max(t.dinh_xuyen);
    kq.xuyen_max_mm = kq.xuyen_max_mm.max(t.xuyen_max_mm);
    kq.gian = kq.gian.max(t.gian);
    kq.phu.gop(&t.phu);
    kq.tu_the.push(t);
}

/// Như `chay_bo` nhưng panic của một bộ chỉ thành lý do trượt (không dừng cả kho).
pub fn chay_bo_bao_ve(t: &ThanThat, bo: BoDo, glb: &str, cao: Option<f32>) -> SoBo {
    let ten = bo.ten.clone();
    catch_unwind(AssertUnwindSafe(|| chay_bo(t, bo, glb, cao))).unwrap_or_else(|e| {
        let m = super::buoc::loi_panic(e);
        SoBo { ten, glb: glb.into(), ly_do: vec![format!("panic: {m}")], ..Default::default() }
    })
}
