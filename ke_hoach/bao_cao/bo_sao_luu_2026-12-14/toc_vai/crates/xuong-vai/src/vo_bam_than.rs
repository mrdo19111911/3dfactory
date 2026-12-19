//! VỎ RỜI BÁM MẶT THÂN TỪNG ĐỈNH (VAI-3.6 vòng 4) — CHƯA NỐI. Đo 2026-12-12 (3 bộ chuẩn, `chan_doan_rong`): thay
//! "một tam giác thân cứng cho cả vỏ" của `vo_theo` bằng cách dưới đây KHÔNG giảm xuyên (65–77 mm: vỏ nổi trên
//! bụng/hông, đùi gập vào khoảng trống) mà lưới đẹp giãn 362 % ở dáng A, 593 % giơ tay → `vo_theo` giữ cứng, xuyên
//! xử lý bằng `day_dep`. Giữ lại để thử với vỏ thật sát da.
//! Vỏ không ghim gần thân hơn gần vải: bám cứng cả vỏ vào một tam giác thân → khi đùi gập cả vỏ quay cứng cắm vào
//! thân (đo: lưới hiển thị xuyên 57–62 mm trong khi proxy chỉ 0–5 mm). Ở đây mỗi đỉnh đẹp bám RIÊNG:
//! 1. Chọn tam giác thân LIÊN TỤC theo lưới vỏ (`bam_mat_chon::chon_tam`: lọc hướng + lan theo cạnh vỏ) — đỉnh kề bám
//!    vùng thân kề nhau. Ngoài bán kính → tam giác gần nhất không lọc.
//! 2. Bản sao VÙNG thân (không phải từng tam giác rời): mọi tam giác thân chạm đỉnh của tam giác đã chọn, đỉnh dùng
//!    CHUNG → pháp tuyến đỉnh của bản sao (`ap_proxy` tính trên proxy) trùng pháp tuyến thân ở 3 đỉnh tam giác chọn.
//!    Mỗi đỉnh bản sao là đỉnh proxy MỚI ghim cứng đúng vào đỉnh thân (cao 0), không ràng buộc kéo/uốn.
//! 3. Toạ độ (trọng tâm, cao dọc pháp tuyến nội suy, phần dư khung) bằng `bam_mat_mot::bam_mot` (Newton có kiểm
//!    nghiệm) — cùng công thức dựng lại với `bam_proxy::ap_bam_proxy` → nghỉ dựng lại đúng, khi thân biến dạng đỉnh
//!    giữ độ cao trên mặt thân (không quay cứng cả vỏ).
//! Vòng trước "neo từng đỉnh" (giãn 10³ %, xuyên 55–82 mm) dùng tam giác thân gần nhất không lọc + bản sao TỪNG tam giác
//! (pháp tuyến = pháp tuyến mặt, gãy giữa tam giác kề) + cao 0 (toàn bộ độ lệch nằm trong khung xoay cứng).
//! Tất định: thứ tự chỉ số cố định.

use crate::bam_mat::ThamSoBamMat;
use crate::bam_mat_chon::{chon_tam, ThanBam};
use crate::bam_mat_mot::bam_mot;
use crate::kieu::{AnhXaBam, ThanMac, Vec3};

/// Bán kính tìm tam giác thân có lọc hướng cho vỏ rời (m).
pub const BAN_KINH_VO: f32 = 0.3;

/// Chỗ bám một đỉnh đẹp vào proxy: tam giác proxy, trọng tâm, cao, phần dư khung.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChoVo {
    pub tam: u32,
    pub bary: Vec3,
    pub cao: f32,
    pub lech: Vec3,
}

/// Proxy đang dựng (thêm bản sao vùng thân vào đây).
pub struct ProxyDung<'a> {
    pub dinh: &'a mut Vec<Vec3>,
    pub tam: &'a mut Vec<[u32; 3]>,
    pub ghim_dinh: &'a mut Vec<u32>,
    pub ghim_bam: &'a mut AnhXaBam,
    pub neo: &'a mut Vec<u32>,
}

/// CSR đỉnh thân → tam giác (thứ tự tăng).
fn dinh_tam(n: usize, tam: &[[u32; 3]]) -> (Vec<u32>, Vec<u32>) {
    let mut ct = vec![0u32; n + 1];
    tam.iter().flatten().for_each(|&i| ct[i as usize + 1] += 1);
    (0..n).for_each(|i| ct[i + 1] += ct[i]);
    let (mut ghi, mut ds) = (ct.clone(), vec![0u32; tam.len() * 3]);
    for (ti, t) in tam.iter().enumerate() {
        for &i in t {
            ds[ghi[i as usize] as usize] = ti as u32;
            ghi[i as usize] += 1;
        }
    }
    (ct, ds)
}

/// Bám các đỉnh đẹp `p` (tam giác vỏ `tam_p`, chỉ số vào `p`) vào thân nghỉ `than`; thêm bản sao vùng thân vào `px`.
/// `tb` = thân đã chuẩn bị (dựng một lần cho mọi vỏ của mảnh). Trả chỗ bám mỗi đỉnh (chỉ số tam giác proxy).
pub fn bam_vo_than(p: &[Vec3], tam_p: &[[u32; 3]], than: &ThanMac, tb: &ThanBam, px: ProxyDung) -> Vec<ChoVo> {
    if p.is_empty() {
        return Vec::new();
    }
    let ts = ThamSoBamMat { kc_mo: BAN_KINH_VO, ..Default::default() };
    let chon = chon_tam(p, tam_p, tb, &ts);
    let tam_chon: Vec<u32> = p
        .iter()
        .zip(&chon.tam)
        .map(|(&q, c)| c.map(|x| x.0).or_else(|| tb.gan_nhat_loc(q, f32::INFINITY, |_| true).map(|x| x.1)).unwrap_or(0))
        .collect();
    // Vùng: mọi tam giác thân chạm một đỉnh của tam giác đã chọn (đủ vòng 1 → pháp tuyến đỉnh đúng).
    let (ct, ds) = dinh_tam(than.dinh.len(), than.tam);
    let mut dung = vec![false; than.dinh.len()];
    tam_chon.iter().for_each(|&t| than.tam[t as usize].iter().for_each(|&v| dung[v as usize] = true));
    let mut trong_vung = vec![false; than.tam.len()];
    for v in (0..dung.len()).filter(|&v| dung[v]) {
        ds[ct[v] as usize..ct[v + 1] as usize].iter().for_each(|&t| trong_vung[t as usize] = true);
    }
    // Đỉnh vùng → chỉ số proxy mới (thứ tự chỉ số thân), ghim cứng một-đỉnh vào tam giác đầu tiên chứa nó.
    let mut moi = vec![u32::MAX; than.dinh.len()];
    for t in (0..than.tam.len()).filter(|&t| trong_vung[t]) {
        than.tam[t].iter().for_each(|&v| moi[v as usize] = 0);
    }
    for v in 0..than.dinh.len() {
        if moi[v] != 0 {
            continue;
        }
        let i = px.dinh.len() as u32;
        moi[v] = i;
        px.dinh.push(than.dinh[v]);
        px.ghim_dinh.push(i);
        px.neo.push(i);
        let t0 = ds[ct[v] as usize];
        let mut b = Vec3::ZERO;
        b[than.tam[t0 as usize].iter().position(|&x| x as usize == v).unwrap_or(0)] = 1.0;
        (px.ghim_bam.tam_than.push(t0), px.ghim_bam.bary.push(b), px.ghim_bam.cao.push(0.0));
    }
    let mut tam_moi = vec![u32::MAX; than.tam.len()];
    for t in (0..than.tam.len()).filter(|&t| trong_vung[t]) {
        tam_moi[t] = px.tam.len() as u32;
        px.tam.push(than.tam[t].map(|v| moi[v as usize]));
    }
    let mut xap_xi = 0u32;
    p.iter()
        .zip(&tam_chon)
        .map(|(&q, &t)| {
            let c = bam_mot(q, t, tb, &mut xap_xi);
            ChoVo { tam: tam_moi[t as usize], bary: c.bary, cao: c.cao, lech: c.lech }
        })
        .collect()
}
