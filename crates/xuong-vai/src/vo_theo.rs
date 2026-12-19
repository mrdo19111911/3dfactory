//! VỎ ĐI THEO (VAI-3.6 vòng 3). Lưới GLB thật của mảnh rộng gồm nhiều VỎ (thành phần liên thông của proxy) rời
//! nhau: bèo, nơ, cổ áo, lớp phủ. Vỏ KHÔNG có ghim nào không tự đứng được: mô phỏng riêng thì rơi tự do (đo: váy
//! `vay_xanh_mu` 20/31 vỏ không ghim, giãn ngay ở dáng đứng). Đã thử và bỏ: khâu vỏ bằng ràng buộc kéo (`khau_vo`,
//! vỏ nặng treo trên mũi khâu giãn 768 %), ghim vỏ xa thẳng vào thân (386 % lúc nghỉ).
//!
//! Luật ở đây: vỏ không ghim KHÔNG mô phỏng — bỏ khỏi proxy, đỉnh đẹp của nó bám vào tam giác neo (toạ độ trọng
//! tâm điểm gần nhất, cao 0, phần dư trong khung tam giác `bam_proxy::khung_tam`):
//! - vỏ gần vải được mô phỏng (vỏ có ghim) hơn gần thân → MỘT tam giác vải gần vỏ nhất cho cả vỏ (cứng tuyệt
//!   đối; neo từng đỉnh vào tam giác vải riêng: tam giác vải nhỏ xoay khác nhau × lệch 4–7 cm → lưới đẹp giãn 10⁴ %);
//! - ngược lại → MỘT tam giác thân gần vỏ nhất (cứng): bản sao tam giác thân (3 đỉnh proxy MỚI ghim cứng đúng
//!   vào 3 đỉnh thân, cao 0; mỗi tam giác thân sao một lần); vai_rong bỏ mọi ràng buộc kéo/uốn của đỉnh neo.
//!   Vỏ cứng KHÔNG né thân: khi đùi gập, vỏ nổi trước bụng/hông cắm vào đùi (lưới hiển thị xuyên 57–62 mm, proxy
//!   0–5 mm) → bước cuối `day_dep` đẩy lưới hiển thị ra khỏi thân.
//!   (Đã thử neo TỪNG ĐỈNH theo tam giác thân gần nó: lưới đẹp giãn 1363–5072 %, xuyên 55–82 mm. Vòng 4 thử lại
//!   có chọn tam giác liên tục + bản sao VÙNG thân + cao dọc pháp tuyến (`vo_bam_than`): xuyên vẫn 65–77 mm (vỏ nổi
//!   trên bụng, đùi gập vào khoảng trống), lưới đẹp giãn 362 % ngay dáng A, 593 % giơ tay (đỉnh vỏ cao vài cm
//!   theo pháp tuyến tay/ngực) → giữ cứng + `day_dep`.)
//! Không vỏ nào có ghim → giữ nguyên. Tất định (thứ tự chỉ số, hoà → chỉ số nhỏ).

use crate::bam_proxy::khung_tam;
use crate::kieu::{AnhXaBam, GhimThan, Proxy, ThanMac, Vec3};
use crate::manh_nho::thanh_phan_tam;
use crate::proxy::ap_proxy;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Khoảng cách lớn nhất (m) từ đỉnh vỏ tới tam giác vải neo để vỏ được theo vải cứng (= `ghim_lui::NGUONG_NOI_MAX`).
pub const TAY_DON_MAX: f32 = 0.05;

/// Kết quả tách vỏ đi theo.
#[derive(Clone, Debug, Default)]
pub struct VoTheo {
    pub proxy: Proxy,
    pub ghim: GhimThan,
    /// Đỉnh proxy là đỉnh neo bản sao tam giác thân (không có ràng buộc kéo/uốn).
    pub neo: Vec<u32>,
    /// Số đỉnh đẹp đi theo vải / theo thân.
    pub theo_vai: u32,
    pub theo_than: u32,
}

/// Mã vỏ mỗi đỉnh proxy (đỉnh không thuộc tam giác nào → u32::MAX) và số vỏ.
fn vo_moi_dinh(so_dinh: usize, tam: &[[u32; 3]]) -> (Vec<u32>, Vec<u32>, usize) {
    let (tp, so) = thanh_phan_tam(so_dinh, tam);
    let mut ma = vec![u32::MAX; so_dinh];
    for (t, &c) in tam.iter().zip(&tp) {
        t.iter().for_each(|&i| ma[i as usize] = c);
    }
    (ma, tp, so)
}

/// Ánh xạ đỉnh i → (tam giác đầu tiên chứa i, toạ độ một-đỉnh, cao 0). Đỉnh mồ côi → tam giác 0, toạ độ 0
/// (không xảy ra với lưới đã kiểm `kiem_luoi`).
fn bam_mot_dinh(n: usize, tam: &[[u32; 3]]) -> AnhXaBam {
    let mut bam = AnhXaBam { tam_than: vec![u32::MAX; n], bary: vec![Vec3::ZERO; n], cao: vec![0.0; n] };
    for (ti, t) in tam.iter().enumerate() {
        for (k, &v) in t.iter().enumerate() {
            if bam.tam_than[v as usize] == u32::MAX {
                bam.tam_than[v as usize] = ti as u32;
                bam.bary[v as usize][k] = 1.0;
            }
        }
    }
    bam.tam_than.iter_mut().filter(|t| **t == u32::MAX).for_each(|t| *t = 0);
    bam
}

/// Loại neo mỗi vỏ không ghim: Some(tam giác vải giữ lại gần vỏ nhất) nếu vỏ gần vải hơn gần thân và khung tam
/// giác đó không suy biến, None = theo thân. `dinh`, `tam` = proxy giữ lại.
fn chon_loai_neo(x: &[Vec3], ma: &[u32], co_ghim: &[bool], kc_vai: &KcLuoi, kc_than: &KcLuoi, dinh: &[Vec3], tam: &[[u32; 3]]) -> (Vec<Option<u32>>, Vec<u32>) {
    let mut gan = vec![((f32::INFINITY, 0u32), f32::INFINITY); co_ghim.len()];
    let mut tn = vec![0u32; co_ghim.len()];
    for (p, &c) in x.iter().zip(ma).filter(|(_, &c)| c != u32::MAX && !co_ghim[c as usize]) {
        let g = &mut gan[c as usize];
        let (q, t) = kc_vai.diem_gan(*p);
        if p.distance(q) < g.0 .0 {
            g.0 = (p.distance(q), t);
        }
        let (q, t) = kc_than.diem_gan(*p);
        if p.distance(q) < g.1 {
            (g.1, tn[c as usize]) = (p.distance(q), t);
        }
    }
    let mut neo: Vec<Option<u32>> = gan
        .iter()
        .zip(co_ghim)
        .map(|(&((dv, tv), dt), &co)| {
            let tot = !co && dv <= dt && khung_tam(tam[tv as usize].map(|k| dinh[k as usize])).iter().all(|v| v.is_finite());
            tot.then_some(tv)
        })
        .collect();
    // Cánh tay đòn: vỏ có đỉnh cách tam giác neo > TAY_DON_MAX thì không theo vải cứng (dây 37 cm neo một tam
    // giác vải ở đầu dây: lệch 33 cm, xuyên thân 10,8 mm ngay dáng A) → theo thân từng đỉnh.
    for (p, &c) in x.iter().zip(ma).filter(|(_, &c)| c != u32::MAX) {
        if let Some(tv) = neo[c as usize] {
            let t = tam[tv as usize].map(|k| dinh[k as usize]);
            if p.distance(diem_gan_tam_giac(*p, t[0], t[1], t[2]).0) > TAY_DON_MAX {
                neo[c as usize] = None;
            }
        }
    }
    (neo, tn)
}

/// Tách vỏ không ghim của `proxy` (ghim `ghim` theo chỉ số đỉnh proxy) thành vỏ đi theo (xem đầu tệp).
/// `than` = thân nghỉ, `kc_than` = `KcLuoi` của nó.
pub fn tach_vo_theo(proxy: Proxy, ghim: GhimThan, than: &ThanMac, kc_than: &KcLuoi) -> VoTheo {
    let n = proxy.dinh.len();
    let (ma, tp, so) = vo_moi_dinh(n, &proxy.tam);
    let mut co_ghim = vec![false; so];
    ghim.dinh.iter().filter(|&&g| ma[g as usize] != u32::MAX).for_each(|&g| co_ghim[ma[g as usize] as usize] = true);
    if !co_ghim.iter().any(|&b| b) || co_ghim.iter().all(|&b| b) {
        return VoTheo { proxy, ghim, ..Default::default() };
    }
    // Đỉnh giữ lại (vỏ có ghim; đỉnh mồ côi giữ nguyên) → chỉ số mới; tam giác giữ lại → chỉ số mới.
    let giu = |i: usize| ma[i] == u32::MAX || co_ghim[ma[i] as usize];
    let mut moi = vec![u32::MAX; n];
    let mut dinh = Vec::new();
    for i in (0..n).filter(|&i| giu(i)) {
        moi[i] = dinh.len() as u32;
        dinh.push(proxy.dinh[i]);
    }
    let mut tam_moi = vec![u32::MAX; proxy.tam.len()];
    let mut tam = Vec::new();
    for (ti, t) in proxy.tam.iter().enumerate().filter(|(ti, _)| co_ghim[tp[*ti] as usize]) {
        tam_moi[ti] = tam.len() as u32;
        tam.push(t.map(|i| moi[i as usize]));
    }
    let kc_vai = KcLuoi::moi(&dinh, &tam);
    let dep0 = ap_proxy(&proxy, &proxy.dinh);
    let mut proxy = proxy;
    if proxy.bam_dep.tam_than.is_empty() {
        // Proxy = chính lưới đẹp: ánh xạ một-đỉnh (tam giác đầu tiên chứa đỉnh), như `proxy_han`.
        proxy.bam_dep = bam_mot_dinh(n, &proxy.tam);
    }
    let (neo_vai, neo_than) = chon_loai_neo(&proxy.dinh, &ma, &co_ghim, &kc_vai, kc_than, &dinh, &tam);
    let (mut gd, mut gb) = (ghim.dinh.iter().map(|&g| moi[g as usize]).collect::<Vec<u32>>(), ghim.bam.clone());
    let mut neo = Vec::new();
    let mut ban_sao = vec![u32::MAX; than.tam.len()];
    let bam_cu = &proxy.bam_dep;
    let (mut theo_vai, mut theo_than) = (0, 0);
    let mut bam = AnhXaBam::default();
    let mut lech = Vec::with_capacity(dep0.len());
    for (i, &p) in dep0.iter().enumerate() {
        let ti = bam_cu.tam_than[i] as usize;
        if tam_moi[ti] != u32::MAX {
            (bam.tam_than.push(tam_moi[ti]), bam.bary.push(bam_cu.bary[i]), bam.cao.push(bam_cu.cao[i]));
            lech.push(proxy.lech_dep.get(i).copied().unwrap_or(Vec3::ZERO));
            continue;
        }
        // Vỏ theo vải → MỘT tam giác vải cho cả vỏ (cứng, cánh tay đòn ≤ TAY_DON_MAX); vỏ xa thân theo thân →
        // MỘT tam giác thân gần vỏ nhất (bản sao 3 đỉnh ghim cứng, mỗi tam giác thân sao một lần).
        let c = tp[ti] as usize;
        let tn = if let Some(tv) = neo_vai[c] {
            theo_vai += 1;
            tv
        } else {
            theo_than += 1;
            let tt = neo_than[c] as usize;
            if ban_sao[tt] == u32::MAX {
                let goc = dinh.len() as u32;
                for (k, &v) in than.tam[tt].iter().enumerate() {
                    dinh.push(than.dinh[v as usize]);
                    (gd.push(goc + k as u32), neo.push(goc + k as u32));
                    let mut b = Vec3::ZERO;
                    b[k] = 1.0;
                    (gb.tam_than.push(tt as u32), gb.bary.push(b), gb.cao.push(0.0));
                }
                ban_sao[tt] = tam.len() as u32;
                tam.push([goc, goc + 1, goc + 2]);
            }
            ban_sao[tt]
        };
        let x = tam[tn as usize].map(|k| dinh[k as usize]);
        let b = diem_gan_tam_giac(p, x[0], x[1], x[2]).1;
        let k = khung_tam(x);
        let d = p - (b.x * x[0] + b.y * x[1] + b.z * x[2]);
        (bam.tam_than.push(tn), bam.bary.push(b), bam.cao.push(0.0));
        lech.push(Vec3::new(d.dot(k[0]), d.dot(k[1]), d.dot(k[2])));
    }
    let lech_dep = if lech.iter().all(|l| *l == Vec3::ZERO) { Vec::new() } else { lech };
    let proxy = Proxy { dinh, tam, bam_dep: bam, lech_dep };
    VoTheo { proxy, ghim: GhimThan { dinh: gd, bam: gb }, neo, theo_vai, theo_than }
}
