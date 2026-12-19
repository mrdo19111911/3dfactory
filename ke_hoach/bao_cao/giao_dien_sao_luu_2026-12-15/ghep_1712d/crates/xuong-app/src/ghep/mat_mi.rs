//! Chia thân thành bộ phận vẽ bằng vật liệu riêng (mắt, răng, lợi, lưỡi, móng) + lông mi, lông mày, lông mu bám da.
//!
//! - KHÔNG đổi topology hay chỉ số đỉnh: nhóm = danh sách tam giác theo ô vật liệu THẬT của nguồn Antonia
//!   (`du_lieu/o_vat_lieu_antonia.u8`, sinh từ `vang/mat/vat_lieu_mat.npz`; tam giác t thuộc mặt t / 2).
//!   Lưới 0 vẫn đủ N đỉnh của thân; các bộ phận sau chép riêng đỉnh của mình (pháp tuyến tính trên cả thân nên
//!   không hở mép). Đĩa mống và con ngươi của nguồn nằm khuất trong cầu mắt → không vẽ, `mat.wgsl` vẽ mống.
//! - uv TĨNH, tính một lần trên lưới nền: mắt = toạ độ vuông góc trục mắt (tâm 0,5 = con ngươi, viền mống 0,2);
//!   da = (độ môi, mặt nạ quầng ngực — `quang_nguc`); trong miệng = (1 ở cửa miệng … 0 ở họng, 0). Đi theo lưới nên đúng ở mọi dáng mặt.
//! Lưới không khớp dữ liệu (nguồn giả, GLB lạ) → không có `PhanMat`, thân vẽ một lưới như cũ.
use crate::ghep::long_mu::long_mu;
use crate::ghep::mat_mi_soi::{long_may, long_mi, BoSoi};
use crate::ghep::quang_nguc;
use crate::kieu::LuoiVe;
use std::path::Path;
use xuong_kieu::kieu::{ke_dinh, phap_tuyen, KhopRigify, Vec2, Vec3};
use xuong_nguon::kieu_ncm::NcmNhanVat;
use xuong_vai::do_may::tam_da;

/// Bộ phận vẽ, ĐÚNG thứ tự lưới tầng GanDa trả ra (`BO_PHAN[i]` ↔ lưới i; 9 lưới khi có `PhanMat`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoPhan {
    Da,
    Mat,
    Rang,
    /// Lợi và khoang miệng.
    Loi,
    Luoi,
    Mong,
    LongMi,
    LongMay,
    /// Lông vùng kín (sợi `long_mu.rs`, bật tắt trong Ngoại hình).
    LongMu,
}

pub const BO_PHAN: [BoPhan; 9] = [
    BoPhan::Da,
    BoPhan::Mat,
    BoPhan::Rang,
    BoPhan::Loi,
    BoPhan::Luoi,
    BoPhan::Mong,
    BoPhan::LongMi,
    BoPhan::LongMay,
    BoPhan::LongMu,
];
/// Số bộ phận là mặt của thân (còn lại là sợi).
const SO_BE: usize = 6;

/// Ô vật liệu của từng mặt tứ giác (0 giác mạc, 1 mống, 2 da khoé mắt, 3 môi, 4 lợi + miệng, 5/6 móng, 7 con
/// ngươi, 8 lòng trắng, 9–12 da, 13 răng, 14 lưỡi).
static O_VAT_LIEU: &[u8] = include_bytes!("../../du_lieu/o_vat_lieu_antonia.u8");
/// Viền mống trên uv (`R_MONG` của `mat.wgsl`).
const UV_MONG: f32 = 0.2;

/// Bộ phận của ô vật liệu; None = không vẽ.
fn bo_phan_cua(o: u8) -> Option<usize> {
    match o {
        0 | 8 => Some(1),
        13 => Some(2),
        4 => Some(3),
        14 => Some(4),
        5 | 6 => Some(5),
        1 | 7 => None,
        _ => Some(0),
    }
}

/// Bộ phận của tam giác `t` của Antonia (như `dung`); `None` = không vẽ, hoặc lưới `so_tam` tam giác không phải Antonia.
pub(super) fn bo_phan_tam(t: usize, so_tam: usize) -> Option<usize> {
    (so_tam == O_VAT_LIEU.len() * 2).then(|| O_VAT_LIEU.get(t / 2).copied().and_then(bo_phan_cua)).flatten()
}

/// Dữ liệu tĩnh của nhân vật nguồn, tính một lần lúc nạp.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhanMat {
    /// uv mới của N đỉnh thân.
    pub uv: Vec<Vec2>,
    /// Tam giác (chỉ số thân) của 6 bộ phận đầu trong `BO_PHAN`.
    pub tam: [Vec<[u32; 3]>; SO_BE],
    /// Đỉnh thân mỗi bộ phận dùng (Da: rỗng = tất cả) và tam giác theo chỉ số riêng.
    rieng: [(Vec<u32>, Vec<[u32; 3]>); SO_BE],
    pub long_mi: BoSoi,
    pub long_may: BoSoi,
    pub long_mu: BoSoi,
    /// Dải vẽ của lông mi, lông mày (điểm bám đôi + tam giác), tính một lần trên lưới nền.
    dai: [(BoSoi, Vec<[u32; 3]>); 2],
}

/// Dựng từ nhân vật nguồn + khớp mặt (thêm khớp thân từ `nv.xuong`); `goc` = thư mục dự án (đọc `antonia_e.toc.npz`).
pub fn nap(goc: &Path, nv: &NcmNhanVat, khop: &KhopRigify) -> Result<PhanMat, String> {
    let nen: Vec<Vec3> = nv.nen[nv.kieu_mac_dinh].iter().map(|p| xuong_nguon::doi_truc::diem(Vec3::from_array(*p))).collect();
    let mut khop = khop.clone();
    quang_nguc::them_khop_than(nv, &mut khop);
    dung(goc, &nen, &nv.tam, &khop)
}

/// Như `nap` trên lưới nền `dinh` hệ glTF; `khop` phải có cả khớp thân (`quang_nguc::them_khop_than`).
pub fn dung(goc: &Path, dinh: &[Vec3], tam: &[[u32; 3]], khop: &KhopRigify) -> Result<PhanMat, String> {
    if tam.len() != O_VAT_LIEU.len() * 2 {
        return Err(format!("lưới {} tam giác không phải Antonia ({})", tam.len(), O_VAT_LIEU.len() * 2));
    }
    let mut p = PhanMat::default();
    for (t, v) in tam.iter().enumerate() {
        if let Some(b) = bo_phan_cua(O_VAT_LIEU[t / 2]) {
            p.tam[b].push(*v);
        }
    }
    for b in 1..SO_BE {
        p.rieng[b] = tach(&p.tam[b], dinh.len());
    }
    p.uv = uv_than(dinh, tam, khop)?;
    let da_mat: Vec<[u32; 3]> = (0..tam.len()).filter(|t| matches!(O_VAT_LIEU[t / 2], 2 | 11)).map(|t| tam[t]).collect();
    p.long_mi = long_mi(goc, dinh, tam, &da_mat)?;
    p.long_may = long_may(dinh, tam, &da_mat, khop)?;
    let mut phap = Vec::new();
    phap_tuyen(dinh, tam, &mut phap);
    p.dai = [&p.long_mi, &p.long_may].map(|s| s.dai(dinh, &phap));
    p.long_mu = long_mu(dinh, tam, &p.tam[0], khop)?;
    Ok(p)
}

/// Đỉnh dùng (tăng dần) + tam giác đánh số lại.
fn tach(tam: &[[u32; 3]], n: usize) -> (Vec<u32>, Vec<[u32; 3]>) {
    let mut moi = vec![u32::MAX; n];
    tam.iter().flatten().for_each(|&i| moi[i as usize] = 0);
    let dinh: Vec<u32> = (0..n as u32).filter(|&i| moi[i as usize] == 0).collect();
    dinh.iter().zip(0u32..).for_each(|(&i, k)| moi[i as usize] = k);
    (dinh, tam.iter().map(|t| t.map(|i| moi[i as usize])).collect())
}

/// Đỉnh (mỗi đỉnh một lần, tăng dần) của các mặt có ô vật liệu thoả `chon`.
fn dinh_cua(tam: &[[u32; 3]], n: usize, chon: impl Fn(u8) -> bool) -> Vec<usize> {
    let mut co = vec![false; n];
    (0..tam.len()).filter(|t| chon(O_VAT_LIEU[t / 2])).for_each(|t| tam[t].iter().for_each(|&i| co[i as usize] = true));
    (0..n).filter(|&i| co[i]).collect()
}

fn uv_than(dinh: &[Vec3], tam: &[[u32; 3]], khop: &KhopRigify) -> Result<Vec<Vec2>, String> {
    let n = dinh.len();
    let mut uv = vec![Vec2::ZERO; n];
    // Môi: trung bình một vòng kề để mép chuyển mềm sang da.
    let moi = dinh_cua(tam, n, |o| o == 3);
    let mieng = dinh_cua(tam, n, |o| matches!(o, 4 | 13 | 14));
    let mut w = vec![0.0f32; n];
    moi.iter().chain(&mieng).for_each(|&i| w[i] = 1.0);
    let (con_tro, ke) = ke_dinh(tam, n);
    for (i, u) in uv.iter_mut().enumerate() {
        let k = &ke[con_tro[i] as usize..con_tro[i + 1] as usize];
        u.x = (w[i] + k.iter().map(|&j| w[j as usize]).sum::<f32>()) / (k.len() + 1) as f32;
    }
    // Trong miệng: tối dần từ 15 mm sau môi, hết màu ở 45 mm.
    let z_moi = moi.iter().map(|&i| dinh[i].z).sum::<f32>() / moi.len().max(1) as f32;
    mieng.iter().for_each(|&i| uv[i].x = 1.0 - ((z_moi - dinh[i].z - 0.015) / 0.03).clamp(0.0, 1.0));
    for dau in [1.0, -1.0] {
        uv_mat(dinh, tam, dau, &mut uv)?;
    }
    // Quầng ngực vào uv.y của đỉnh CHỈ thuộc da (không chạm mắt, miệng, móng).
    let khac = dinh_cua(tam, n, |o| bo_phan_cua(o) != Some(0));
    let da: Vec<usize> = dinh_cua(tam, n, |o| bo_phan_cua(o) == Some(0)).into_iter().filter(|i| khac.binary_search(i).is_err()).collect();
    quang_nguc::mat_na(dinh, &da, quang_nguc::tam_nguc(dinh, &da, khop)?, &mut uv);
    Ok(uv)
}

/// uv một mắt (`dau` = dấu của x: +1 trái, −1 phải).
fn uv_mat(dinh: &[Vec3], tam: &[[u32; 3]], dau: f32, uv: &mut [Vec2]) -> Result<(), String> {
    let mot_ben = |chon: &dyn Fn(u8) -> bool| -> Vec<usize> {
        dinh_cua(tam, dinh.len(), chon).into_iter().filter(|&i| dinh[i].x * dau > 0.0).collect()
    };
    let (cau, mong, giac) = (mot_ben(&|o| matches!(o, 0 | 8)), mot_ben(&|o| matches!(o, 1 | 7)), mot_ben(&|o| o == 0));
    if cau.is_empty() || mong.is_empty() || giac.is_empty() {
        return Err("thiếu mặt của mắt".into());
    }
    let tb = |ds: &[usize]| ds.iter().map(|&i| dinh[i]).sum::<Vec3>() / ds.len() as f32;
    let (tam_cau, tam_mong) = (tb(&cau), tb(&mong));
    // Trục mắt = pháp tuyến đĩa mống (cộng theo diện tích), hướng ra trước.
    let phap = (0..tam.len()).filter(|t| matches!(O_VAT_LIEU[t / 2], 1 | 7) && dinh[tam[*t][0] as usize].x * dau > 0.0);
    let truc = phap.map(|t| tam[t].map(|i| dinh[i as usize])).map(|[a, b, c]| (b - a).cross(c - a)).sum::<Vec3>().normalize();
    let truc = truc * (tam_mong - tam_cau).dot(truc).signum();
    let ngang = Vec3::Y.cross(truc).normalize();
    let len = truc.cross(ngang);
    let vuong = |i: usize| Vec2::new((dinh[i] - tam_mong).dot(ngang), (dinh[i] - tam_mong).dot(len));
    // Viền mống = vành trong của mép giác mạc (đỉnh chung giữa giác mạc và lòng trắng).
    let trang = dinh_cua(tam, dinh.len(), |o| o == 8);
    let r = giac.iter().filter(|i| trang.binary_search(i).is_ok()).map(|&i| vuong(i).length()).fold(f32::INFINITY, f32::min);
    if !r.is_finite() {
        return Err("không thấy viền giác mạc".into());
    }
    for i in cau {
        let q = vuong(i) * (UV_MONG / r);
        // Nửa sau cầu mắt: đẩy ra ngoài rìa để không có mống thứ hai.
        let q = if (dinh[i] - tam_cau).dot(truc) < 0.0 { q.normalize_or(Vec2::X) * 0.5 } else { q.clamp_length_max(0.5) };
        uv[i] = Vec2::splat(0.5) + q;
    }
    Ok(())
}

impl PhanMat {
    /// Tam giác còn vẽ của lưới da và lưới móng: (chỉ số lưới trong `BO_PHAN`, tam giác). `da_an` (theo đỉnh thân) = phần
    /// nằm dưới đồ; `None` hoặc sai cỡ → đủ.
    pub fn tam_con(&self, da_an: Option<&[bool]>) -> [(usize, Vec<[u32; 3]>); 2] {
        const MONG: usize = BoPhan::Mong as usize;
        let (ds, mong) = &self.rieng[MONG];
        let Some(an) = da_an.filter(|a| a.len() == self.uv.len()) else {
            return [(0, self.tam[0].clone()), (MONG, mong.clone())];
        };
        let an_mong: Vec<bool> = ds.iter().map(|&i| an[i as usize]).collect();
        [(0, tam_da(&self.tam[0], an)), (MONG, tam_da(mong, &an_mong))]
    }

    /// Lưới vẽ theo thứ tự `BO_PHAN` từ thân đã gắn da (`phap` tính trên cả thân).
    pub fn luoi(&self, vi_tri: Vec<Vec3>, phap: Vec<Vec3>) -> Vec<LuoiVe> {
        self.luoi_theo(vi_tri, phap, true)
    }

    /// Như `luoi`; `long_mu = false` → lưới lông vùng kín RỖNG (0 đỉnh): không gắn da, không tải GPU, vẫn đủ 9 lưới
    /// để chỉ số `BO_PHAN` (và `ma_chon` của tóc/vải sau nó) không đổi.
    pub fn luoi_theo(&self, vi_tri: Vec<Vec3>, phap: Vec<Vec3>, long_mu: bool) -> Vec<LuoiVe> {
        let mut ra = Vec::with_capacity(BO_PHAN.len());
        let chon = |ds: &[u32], v: &[Vec3]| ds.iter().map(|&i| v[i as usize]).collect::<Vec<_>>();
        let phu: Vec<LuoiVe> = self.rieng[1..]
            .iter()
            .map(|(ds, tam)| LuoiVe {
                vi_tri: chon(ds, &vi_tri),
                phap: chon(ds, &phap),
                uv: Some(ds.iter().map(|&i| self.uv[i as usize]).collect()),
                tam: tam.clone(),
                dong: true,
            })
            .chain(self.dai.iter().map(|(s, tam)| s.luoi_dai(tam, &vi_tri, &phap)))
            .chain([if long_mu { self.long_mu.luoi(&vi_tri, &phap) } else { LuoiVe { dong: true, ..Default::default() } }])
            .collect();
        ra.push(LuoiVe { vi_tri, phap, uv: Some(self.uv.clone()), tam: self.tam[0].clone(), dong: true });
        ra.extend(phu);
        ra
    }
}
