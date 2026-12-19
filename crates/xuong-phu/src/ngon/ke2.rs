//! LUẬT KẼ (DA đợt 13, tuỳ chọn `CauHinhNgon2::ke2`, mặc định TẮT = trả bản sao, trùng từng bit). Chỉ ĐỔI DA, không
//! thêm xương, không thêm ghi ⇒ tính/nướng như cũ.
//!
//! Chẩn đoán (`xuong-do-da/tests/ngon4_cong.rs`, tư thế "chỉ 4 ngón" = 4 ngón dài gập như cổng, cái nghỉ, `GOC_GON`):
//! lật T/P 7/9, ở da dính HAI chuỗi ngón kề — kẽ nhẫn–út (đốt 1 nhẫn ≈ đốt 1 út, 0,3–0,6 mỗi bên) và lòng bàn gần gốc
//! út (múi gốc gọn của nhẫn/út/giữa cùng kéo một đỉnh). Đối chứng "mỗi tam giác chỉ giữ bàn + chuỗi trội" hết 15/16 ⇒
//! nguyên nhân là TRỘN HAI CHUỖI; "bỏ xương sửa" hết 0/16; "4 ngón cùng trục gập" còn 4/8 ⇒ cả lệch trục lẫn lệch tâm.
//! Hai chuỗi quay quanh hai tâm lệch Δc: LBS cộng d ⊗ ∇w (d = (I − R)Δc, 9–27 mm ở 80°) vào gradient biến dạng; tam
//! giác lật khi ∇w·Rᵀd < −1 — tức trọng số đổi nhanh theo hướng xấu (không phải nếp gấp trong một chuỗi).
//!
//! Luật chọn (`ke2_doc.rs`, theo cấu trúc cây, không tên xương): ở đỉnh trộn hai chuỗi KỀ có đốt 1 gần song song, đặt
//! lại tỉ lệ hai chuỗi theo DỐC tuyến tính dọc đoạn nối hai gốc (đầu đốt 1) ⇒ ∇w ∥ Δc, |∇w| = 1/|Δc| ⇒ ∇w·Rᵀd =
//! −(1 − cos θ)|Δc⊥|²/|Δc|² > −1 (cùng trục) ⇒ không lật; trộn với tỉ lệ cũ theo μ(r0) + khuếch tán phần đổi để mép
//! dải liên tục. Các luật khác đã thử, TỆ HƠN (giữ để tái hiện, `ke2_thu.rs`): phần chung về bàn (κ), làm gắt (mũ),
//! làm mượt tỉ lệ, chỉ xương sửa gốc; xương kẽ vòng 6 (`ke.rs`) — số ở `SO_SANH_PHU.md` "Đợt 13".
//!
//! Chung: chuỗi của mỗi xương (`chuoi_cua_xuong`) — bàn = xương có ≥ 3 chuỗi con (`nhan::chuoi_ngon`); xương dưới đốt 1
//! của chuỗi c thuộc c; xương sửa khớp gốc (cha là bàn) thuộc chuỗi của `duoi` trong ghi "ngon". Tổng hàng giữ nguyên;
//! số xương/đỉnh ≤ `k_max`; hàng không đổi giữ NGUYÊN từng bit.

use std::collections::HashMap;

use xuong_kieu::kieu::{BoKhung, Da, LopXuong, NhanVat};

use super::nhan::chuoi_ngon;
use crate::kieu::{GhiPhu, LoiPhu};

/// Cấu hình luật kẽ. Mọi trường 0/false (`Default`) → TẮT.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CauHinhKe2 {
    /// Phần chung giữa các chuỗi nhường cho bàn (0..1).
    pub kappa: f64,
    /// Trần số xương mỗi đỉnh sau khi nhường (0 = không trần).
    pub k_max: usize,
    /// Mũ làm GẮT phần chuỗi: a_c ← A·a_c^mu / Σ a^mu (A = tổng phần ngón, giữ nguyên); ≤ 1 = không.
    pub mu: f64,
    /// Số vòng làm mượt tỉ lệ chuỗi trên lưới (0 = không).
    pub muot: usize,
    /// Chỉ xét xương sửa khớp GỐC (cha là bàn); xương chính/đốt ngón coi như ngoài ngón.
    pub chi_goc: bool,
    /// Dốc theo ĐƯỜNG NỐI hai gốc chuỗi (`ram_doc`): mức thay tỉ lệ hai chuỗi trội bằng dốc tuyến tính; 0 = không.
    pub ram: f64,
    /// Dốc chỉ cho cặp chuỗi có đốt 1 lệch hướng ≤ góc này (rad; lập luận dốc cần hai chuỗi gập quanh gần cùng trục);
    /// ≤ 0 = mọi cặp.
    pub ram_goc: f64,
    /// Mũ γ của mức trộn μ = min(1, β·(4·r0·(1 − r0))^γ); ≤ 0 → 1. γ > 1: μ ≈ 0 bậc cao ở mép dải (không dốc gắt ở mép).
    pub ram_mu: f64,
    /// Trần thay đổi tỉ lệ mỗi đỉnh |r − r0| ≤ `ram_tran` (≤ 0 = không trần).
    pub ram_tran: f64,
    /// Số vòng khuếch tán phần THAY ĐỔI của dốc trên lưới (chỉ đỉnh đã dính ≥ 2 chuỗi; đỉnh một chuỗi giữ 0).
    pub ram_muot: usize,
    /// Dốc chỉ cho cặp có |Δc·ŷ| / |Δc| ≥ `ram_lech` (ŷ = hướng TB hai đốt 1: hai gốc lệch nhau DỌC ngón); 0 = mọi cặp.
    pub ram_lech: f64,
    /// Sau khi đổi da: đo lại bảng K của các ghi "ngon" trên da mới (`them_vao2`).
    pub can_lai: bool,
}

impl CauHinhKe2 {
    pub fn tat(&self) -> bool {
        self.kappa <= 0.0 && self.mu <= 1.0 && self.muot == 0 && self.ram <= 0.0
    }
}

/// (bàn, chỉ số chuỗi trong `chuoi_ngon(bàn)`) của mỗi xương; None = ngoài ngón (kể cả chính xương bàn).
pub fn chuoi_cua_xuong(kh: &BoKhung, ghi: &[GhiPhu]) -> Vec<Option<(usize, usize)>> {
    let n = kh.so_xuong();
    let mut dau: Vec<Option<(usize, usize)>> = vec![None; n];
    for b in 0..n {
        for (i, c) in chuoi_ngon(kh, b).iter().enumerate() {
            dau[c[0]] = Some((b, i));
        }
    }
    let mut ra: Vec<Option<(usize, usize)>> = (0..n).map(|x| {
        let mut r = x;
        loop {
            if let Some(c) = dau[r] { return Some(c) }
            r = kh.xuong[r].cha?;
        }
    }).collect();
    for g in ghi.iter().filter(|g| g.loai == "ngon") {
        let Some(d) = g.duoi.as_deref().and_then(|d| kh.vi_tri(d)) else { continue };
        let Some(c) = ra[d] else { continue };
        for x in g.ten.iter().filter_map(|t| kh.vi_tri(t)) {
            ra[x] = Some(c);
        }
    }
    ra
}

/// Phần chuỗi ngón của một đỉnh: bàn + phần mỗi chuỗi (chỉ số trong `chuoi_ngon(bàn)`, ≤ `SO_CHUOI`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Phan {
    pub(super) ban: usize,
    pub(super) a: [f64; SO_CHUOI],
}

/// Số chuỗi tối đa mỗi bàn được xét.
pub(super) const SO_CHUOI: usize = 8;

/// Phần chuỗi của mọi đỉnh (None = không dính ngón nào).
fn phan_dinh(da: &Da, chu: &[Option<(usize, usize)>]) -> Vec<Option<Phan>> {
    (0..da.so_dinh()).map(|v| {
        let (x, w) = da.hang(v);
        let mut theo_ban: Vec<Phan> = Vec::new();
        for (&b, &g) in x.iter().zip(w) {
            let Some((ban, c)) = chu[b as usize].filter(|c| c.1 < SO_CHUOI) else { continue };
            let i = theo_ban.iter().position(|p| p.ban == ban).unwrap_or_else(|| {
                theo_ban.push(Phan { ban, a: [0.0; SO_CHUOI] });
                theo_ban.len() - 1
            });
            theo_ban[i].a[c] += g as f64;
        }
        theo_ban.into_iter().max_by(|p, q| p.a.iter().sum::<f64>().total_cmp(&q.a.iter().sum::<f64>()))
    }).collect()
}

/// Hàng mới của đỉnh có phần `q` (gốc) → đích (`ke2_thu::dich`): xương chuỗi c nhân t_c / a_c; chuỗi mới (a_c = 0) nhận đốt 1
/// `dau[c]`; phần nhường về xương bàn. None = không đổi.
fn hang_moi(x: &[u32], w: &[f32], chu: &[Option<(usize, usize)>], q: &Phan, goc: &Phan, ch: &CauHinhKe2,
            dau: &[usize]) -> Option<Vec<(u32, f32)>> {
    let (t, ve) = super::ke2_thu::dich(q, ch);
    if ve == 0.0 && t.iter().zip(&goc.a).all(|(a, b)| (a - b).abs() <= 1e-12 * b.abs().max(1e-300)) {
        return None;
    }
    let mut r: Vec<(u32, f64)> = x.iter().zip(w).map(|(&b, &g)| match chu[b as usize] {
        Some((ban, c)) if ban == goc.ban && c < SO_CHUOI => (b, g as f64 * t[c] / goc.a[c].max(1e-300)),
        _ => (b, g as f64),
    }).collect();
    for c in (0..SO_CHUOI.min(dau.len())).filter(|&c| goc.a[c] <= 0.0 && t[c] > 1e-6) {
        r.push((dau[c] as u32, t[c]));
    }
    match r.iter_mut().find(|e| e.0 as usize == goc.ban) { Some(e) => e.1 += ve, None => r.push((goc.ban as u32, ve)) }
    r.retain(|e| e.1 > 0.0);
    r.sort_by(|p, q| q.1.total_cmp(&p.1));
    if ch.k_max > 0 && r.len() > ch.k_max {
        r.truncate(ch.k_max);
    }
    let tong: f64 = r.iter().map(|e| e.1).sum();
    let tong0: f64 = w.iter().map(|&g| g as f64).sum();
    Some(r.into_iter().map(|(b, g)| (b, (g * tong0 / tong) as f32)).collect())
}

/// Áp luật lên da của `nv` (`ghi` = mọi ghi xương phụ của `nv`). Tắt → bản sao.
pub fn tron_ke(nv: &NhanVat, ghi: &[GhiPhu], ch: &CauHinhKe2) -> Result<NhanVat, LoiPhu> {
    if ch.tat() {
        return Ok(nv.clone());
    }
    let da = nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?;
    let mut chu = chuoi_cua_xuong(&nv.khung, ghi);
    if ch.chi_goc {
        let kh = &nv.khung;
        let bo = |x: usize, c: (usize, usize)| kh.xuong[x].cha != Some(c.0) || kh.xuong[x].lop == LopXuong::Chinh;
        chu.iter_mut().enumerate().for_each(|(x, c)| if c.is_some_and(|c| bo(x, c)) { *c = None });
    }
    let goc = phan_dinh(da, &chu);
    let mut p = goc.clone();
    super::ke2_thu::lam_muot(&mut p, &nv.tam, ch.muot);
    if ch.ram > 0.0 {
        super::ke2_doc::ap_doc(&mut p, &goc, nv, ch);
    }
    let mut dau_cua: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut moi = Da { con_tro: vec![0], xuong: Vec::with_capacity(da.xuong.len()), trong_so: Vec::with_capacity(da.xuong.len()) };
    for v in 0..da.so_dinh() {
        let (x, w) = da.hang(v);
        let r = match (&p[v], &goc[v]) {
            (Some(q), Some(g0)) => {
                let dau = dau_cua.entry(g0.ban).or_insert_with(|| chuoi_ngon(&nv.khung, g0.ban).iter().map(|c| c[0]).collect());
                hang_moi(x, w, &chu, q, g0, ch, dau)
            }
            _ => None,
        };
        match r {
            None => {
                moi.xuong.extend_from_slice(x);
                moi.trong_so.extend_from_slice(w);
            }
            Some(r) => r.into_iter().for_each(|(b, g)| {
                moi.xuong.push(b);
                moi.trong_so.push(g);
            }),
        }
        moi.con_tro.push(moi.xuong.len() as u32);
    }
    Ok(NhanVat { da: Some(moi), ..nv.clone() })
}
