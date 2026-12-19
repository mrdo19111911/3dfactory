//! GỐC 4 NGÓN khi nắm tay (DA đợt 14) — ỨNG VIÊN, lớp bọc ngoài, mặc định TẮT: "DQS cục bộ" ở khớp gốc ngón bằng
//! xương sửa (app vẫn LBS).
//!
//! Chẩn đoán (`xuong-do-da/tests/goc_ngon_cd.rs`, mốc `ke_hoach/bao_cao/da_nguong_moc.md`): da ngón của app (không ngón)
//! = da gốc rig (B_LBS) TỪNG SỐ ở 30 ô nắm tay; mốc B_DQS đạt V gốc giữa/út chỉ nhờ PHÉP TRỘN DQS (cùng trọng số).
//! Với hai xương chung tâm khớp (bàn, đốt 1), DQS = quay cứng quanh tâm khớp một phần góc ≈ w·θ (LBS thì kéo dây cung ⇒
//! hụt thể tích). Luật (theo cấu trúc, không tên):
//! 1. Khớp gốc = (bàn, đốt 1) với "bàn" có ≥ 3 chuỗi ngón (`nhan::chuoi_ngon`); tuỳ chọn bỏ chuỗi LỆCH (đốt 1 lệch
//!    ≥ `goc_lech` rad với chuỗi kề gần nhất — `ngon_cai::ro::goc_ke`; Antonia: ngón cái).
//! 2. Mỗi khớp thêm `so_vong` xương THANG (con của bàn, nghỉ trùng đốt 1, quay phần f_k = k/(N+1) góc đốt 1 quanh tâm
//!    khớp, không đẩy K) — tính bằng đúng ghi "ngon" sẵn có (`ban_le_tinh::tinh_sua`, bảng K = 0).
//! 3. Mỗi đỉnh: phần trọng số bàn chia cho các đốt 1 theo tỉ lệ đốt 1; cặp (bàn, đốt 1) tổng P, vị trí t = Σw·f / P
//!    (bàn f = 0, đốt 1 f = 1, múi gốc gọn của nền f = ½ khi `thay_goc`) ⇒ phần `tron`·P trải lên thang theo hàm mũ tam
//!    giác (`trong_so::mu`) — đỉnh ở t quay đúng t·θ quanh tâm khớp; phần còn lại giữ như nền. Hàng đổi cắt ≤ `k_dinh`.
//! Tắt (`so_vong` = 0) → đúng `ngon_cai::them_vao(nv, &co_so)` (= `ngon::them_vao(nv, &GOC_GON)` khi `co_so` = `NEN`).

mod thang;

use xuong_kieu::kieu::{LopXuong, NhanVat};

use super::nhan::chuoi_ngon;
use super::{CauHinhNgon, CauHinhNgon2};
use crate::kieu::{BangK, GhiPhu, LoiPhu};
use crate::ngon_cai::{self, CauHinhNgonCai};
use crate::trong_so as ts;

/// Khoá `bo_sung` đánh dấu ghi thang gốc (chỉ để đọc lại; tính như ghi "ngon" thường).
pub const KHOA_GOC4: &str = "goc4";

/// Cấu hình bọc ngoài. `Default` = TẮT (và nền tắt ⇒ y nguyên).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhGoc4 {
    /// Nền xương ngón (`ngon_cai`: `NEN` = `GOC_GON`, hoặc `DE_XUAT_CAI`).
    pub co_so: CauHinhNgonCai,
    /// Số xương thang mỗi khớp gốc; 0 = TẮT.
    pub so_vong: usize,
    /// Gộp múi gốc gọn của nền (ghi "ngon" cùng (bàn, đốt 1)) vào thang theo phần gập của nó (bỏ phần đẩy K).
    pub thay_goc: bool,
    /// > 0: bỏ chuỗi lệch ≥ `goc_lech` rad (giữ nền ở đó); 0 = mọi chuỗi.
    pub goc_lech: f64,
    /// Phần cặp (bàn, đốt 1) chuyển sang thang (1 = DQS cục bộ đủ; 0 = như nền).
    pub tron: f64,
    /// Trần số xương mỗi hàng đã đổi.
    pub k_dinh: usize,
}

impl CauHinhGoc4 {
    /// Nền = `GOC_GON` qua `ngon_cai` (kẽ, rò, bỏ lệch đều tắt ⇒ = `ngon::them_vao(nv, &GOC_GON)` từng bit).
    pub const NEN: CauHinhNgonCai = CauHinhNgonCai {
        co_so: CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ke2: CauHinhNgonCai::DE_XUAT_CAI.co_so.ke2 },
        ro: CauHinhNgonCai::DE_XUAT_CAI.ro,
        bo_lech: 0,
        goc_lech: 0.0,
    };
    /// ỨNG VIÊN đợt 14, CHƯA ĐẠT (không thêm ô nào; V gốc giữa 0,83 → 0,88, nhẫn 0,89 → 0,84 tệ hơn), mặc định TẮT;
    /// số: `SO_SANH_PHU.md` "Gốc 4 ngón khi nắm tay (đợt 14)".
    pub const DE_XUAT_GOC: CauHinhGoc4 =
        CauHinhGoc4 { co_so: Self::NEN, so_vong: 8, thay_goc: true, goc_lech: 0.3, tron: 1.0, k_dinh: 6 };

    pub fn tat(&self) -> bool {
        self.so_vong == 0 || self.tron <= 0.0
    }
}

/// Các khớp gốc (bàn, đốt 1) nhận thang: mọi chuỗi ngón, bỏ chuỗi lệch khi `goc_lech` > 0.
pub fn khop_goc(nv: &NhanVat, goc_lech: f64) -> Vec<(usize, usize)> {
    let kh = &nv.khung;
    let (_, goc) = ngon_cai::ro::ma_chuoi(kh);
    (0..goc.len())
        .filter(|&i| goc_lech <= 0.0 || ngon_cai::ro::goc_ke(kh, &goc, i) < goc_lech)
        .map(|i| goc[i])
        .filter(|&(b, _)| !chuoi_ngon(kh, b).is_empty())
        .collect()
}

/// Dựng nền (`ngon_cai::them_vao`) rồi thêm thang gốc. Tắt → đúng nền.
pub fn them_vao(nv: &NhanVat, ch: &CauHinhGoc4) -> Result<NhanVat, LoiPhu> {
    let nen = ngon_cai::them_vao(nv, &ch.co_so)?;
    if ch.tat() {
        return Ok(nen);
    }
    let goc = khop_goc(&nen, ch.goc_lech);
    if goc.is_empty() {
        return Ok(nen);
    }
    them_thang(&nen, &goc, ch)
}

/// Thêm `so_vong` xương thang cho mỗi khớp trong `goc` + chia lại da (`thang::chia`).
fn them_thang(nv: &NhanVat, goc: &[(usize, usize)], ch: &CauHinhGoc4) -> Result<NhanVat, LoiPhu> {
    let kh = &nv.khung;
    let da = nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?;
    let mut ghi_du = GhiPhu::doc_tu(nv)?;
    let n = ch.so_vong;
    let (mut ten, mut cha, mut nghi, mut dai, mut ghi) = (vec![], vec![], vec![], vec![], vec![]);
    let mut cot = Vec::with_capacity(goc.len());
    for &(b, d) in goc {
        let duoi = &kh.xuong[d].ten;
        let moi: Vec<String> = (1..=n).map(|k| format!("{duoi}_suaD{k}")).collect();
        if moi.iter().any(|t| kh.vi_tri(t).is_some()) {
            return Err(LoiPhu::DaCoXuongPhu(duoi.clone()));
        }
        let dau = (kh.so_xuong() + ten.len()) as u32;
        cot.push(thang::Cap { ban: b as u32, dot: d as u32, thang: (0..n as u32).map(|k| dau + k).collect(),
                              mui: if ch.thay_goc { mui_goc(kh, &ghi_du, b, d) } else { Vec::new() } });
        ten.extend(moi.iter().cloned());
        cha.extend(std::iter::repeat_n(b, n));
        nghi.extend(std::iter::repeat_n(kh.xuong[d].nghi, n));
        dai.extend(std::iter::repeat_n(kh.xuong[d].dai * 0.5, n));
        let mut bo_sung = std::collections::BTreeMap::new();
        bo_sung.insert(KHOA_GOC4.to_string(), "thang".to_string());
        ghi.push(GhiPhu { loai: "ngon".into(), tren: kh.xuong[b].ten.clone(), duoi: Some(duoi.clone()), ten: moi,
                          he_so: (1..=n).map(|k| k as f32 / (n + 1) as f32).collect(),
                          ban_kinh: kh.xuong[d].dai * 0.25, rong: 0.0, bang_k: Some(BangK::khong()), bo_sung,
                          ..Default::default() });
    }
    let khung = ts::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    let da = thang::chia(da, &cot, ch.tron, ch.k_dinh);
    let mut ra = NhanVat { khung, da: Some(da), ..nv.clone() };
    ghi_du.extend(ghi);
    GhiPhu::ghi_vao(&ghi_du, &mut ra);
    Ok(ra)
}

/// Múi của ghi "ngon" (bàn `b` → đốt 1 `d`) sẵn có trong nền: (cột, phần gập f).
fn mui_goc(kh: &xuong_kieu::kieu::BoKhung, ghi: &[GhiPhu], b: usize, d: usize) -> Vec<(u32, f64)> {
    ghi.iter()
        .filter(|g| g.loai == "ngon" && g.tren == kh.xuong[b].ten && g.duoi.as_deref() == Some(kh.xuong[d].ten.as_str()))
        .flat_map(|g| g.ten.iter().enumerate().filter_map(|(k, t)| {
            kh.vi_tri(t).map(|j| (j as u32, g.he_so.get(k).map_or(0.5, |&f| f as f64)))
        }))
        .collect()
}
