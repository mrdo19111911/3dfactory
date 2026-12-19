//! Hình sửa TIẾP XÚC của vùng mí (MAT-5.2), ghép từ bộ giải `mi_tiep` (lõi `mi_cap`). Chạy sau xương dải + đẩy ra
//! + hình sửa nhắm, theo thứ bậc (mỗi bước giải PHẦN CÒN LẠI trên dáng đã có mọi hình trước):
//! 1. Núm nhìn một mình, rồi núm mí (nhắm/nheo/mở to) nhìn thẳng: giải ở các mốc w 0,25…1, ghép TUYẾN TÍNH TỪNG
//!    ĐOẠN qua mốc (kiểu in-between): hình thứ a kích bằng dốc (núm, mốc a) = clamp(w / mốc a, 0, 1); tổ hợp các dốc
//!    = đường gấp khúc qua (0, 0) và các mốc. Giữa hai mốc là tổ hợp lồi hai delta đã đạt: không vọt như đa thức
//!    (lượt 3: hệ số 23–50 mm triệt tiêu nhau, giãn 2,07–2,16× giữa mốc). Mí không có tiêu chí C1 (5.2).
//! 2. Núm mí × hướng nhìn (4 núm rồi 4 chéo): giải ở lưới (mí ∈ `moc_mi`: nhắm 0,25…1, nheo / mở to {0,5; 1}) ×
//!    (nhìn ∈ {0,5; 1}), ghép TÍCH TENSOR dốc
//!    (kích = dốc mí × dốc nhìn) — song tuyến tính trên mỗi ô. Hình chỉ có mặt khi CẢ mí lẫn nhìn bật, nên dáng
//!    nhìn thẳng (và khe nhắm) không đổi.
//! 3. Nhắm × nheo: một hình kích (nhắm, 0,5) × nheo, đủ ở (0,5; 1) và (1; 1).
//! Hình sinh ở bên trái rồi lật gương (bộ giải gộp ràng buộc hai bên). Nhóm đã sạch không thêm hình.

use crate::go_cai_sua::MOC_HAM;
use crate::kieu::{NutArkit, RaVung, TrongNut, Vec3};
use crate::mi_cap::BoGo;
use crate::mi::mi_gian::ChongGian;
use crate::mi::mi_kin::Kin;
use crate::mi_tiep::{nhom_trung, Giai, CAP_NUT};
use crate::mi_truoc::DatTruoc;
use crate::mi_truong::TruongMi;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::{hinh_sua, NenVung};
use xuong_mat::kieu::HinhSua;
use xuong_mat_hinh::kieu::Ke;
use NutArkit::*;

mod do_hinh;
mod doc;
mod tich;
use do_hinh::{bam_hinh, Do};
use doc::{he_doc, to_hop};
use tich::{ho_bai, nhom_tich};

/// Tham số (× bán kính lòng trắng r).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatTiep {
    pub bat: bool,
    /// Khe tới nhãn cầu giữ cho đỉnh nghỉ cách xa hơn (kế hoạch ≥ 0,2 mm; Antonia 0,0167 × 12,59 = 0,21 mm).
    pub khe_cau: f32,
    /// Bán kính trắc địa lan điều hoà.
    pub lan: f32,
    pub so_vong: usize,
    /// Chống giãn / lật (`mi_gian`): (trần đích, ngưỡng bật) của tỉ số dài dáng / dài nghỉ; trần ≤ 0 = tắt.
    pub gian: (f32, f32),
}

impl Default for DatTiep {
    fn default() -> Self {
        DatTiep { bat: true, khe_cau: 0.0167, lan: 0.12, so_vong: 80, gian: (1.9, 2.0) }
    }
}

const MI: [NutArkit; 3] = [EyeBlinkLeft, EyeSquintLeft, EyeWideLeft];
const NHIN: [NutArkit; 4] = [EyeLookUpLeft, EyeLookDownLeft, EyeLookOutLeft, EyeLookInLeft];

fn phai(n: NutArkit) -> NutArkit {
    CAP_NUT.iter().find(|x| x.0 == n).map_or(n, |x| x.1)
}

fn w_cua(nut: &[(NutArkit, f32)]) -> TrongNut {
    let mut w = [0.0f32; 52];
    nut.iter().for_each(|(k, h)| w[k.chi_so()] += *h);
    w
}

fn khac_0(d: &[Vec3]) -> bool {
    d.iter().any(|v| *v != Vec3::ZERO)
}

/// Hình có dời lớn nhất dưới mức này (m) thì bỏ.
const DOI_NHO: f32 = 1e-6;

/// Hai hình (trái, phải) từ delta đủ hai bên; kích viết theo núm trái. Bên gần như không dời thì bỏ.
fn hai_ben(ten: &str, kich: &[(NutArkit, f32)], d: &[Vec3], trai: &[bool]) -> Vec<HinhSua> {
    (0..2)
        .filter_map(|b| {
            let mot: Vec<Vec3> = d.iter().zip(trai).map(|(v, &t)| if t == (b == 0) { *v } else { Vec3::ZERO }).collect();
            if mot.iter().all(|v| v.length() < DOI_NHO) {
                return None;
            }
            let mut h = hinh_sua(format!("{ten}.{}", ["L", "R"][b]), kich[0].0, &mot);
            h.kich = kich.iter().map(|&(n, m)| (if b == 0 { n } else { phai(n) }, m)).collect();
            Some(h)
        })
        .collect()
}

/// Bước 1: tuyến tính từng đoạn qua mốc cho núm `nut` từ delta `dm` ở các mốc.
fn mot_nut(ra: &mut RaVung, nut: NutArkit, dm: &[Vec<Vec3>], trai: &[bool]) {
    if !dm.iter().any(|d| khac_0(d)) {
        return;
    }
    for (a, he) in he_doc(&MOC_HAM, 1).iter().enumerate() {
        ra.sua.extend(hai_ben(&format!("mi.tiep.{}.doc{}", nut.ten(), a + 1), &[(nut, MOC_HAM[a])], &to_hop(he, dm), trai));
    }
}

/// Mức nhìn của lưới tích.
const MUC: [f32; 2] = [0.5, 1.0];

/// Thêm các hình sửa tiếp xúc vào `ra.sua`; `them` (hình nhắm × nhìn mang theo quay, `mi_len`) chen sau bước 1. Dáng nhắm
/// kín còn khe thì bộ giải khép thêm (`mi_kin`, theo `truoc`). Trả số hình thêm.
pub fn sua_tiep(ra: &mut RaVung, nen: &NenVung, mat: &[MatCau; 2], tr: &TruongMi, an: &[bool], (dat, truoc): (&DatTiep, &DatTruoc), them: &dyn Fn(&RaVung) -> Vec<HinhSua>) -> usize {
    if !dat.bat {
        return 0;
    }
    let mut do_ = Do::moi();
    let r = mat[0].r_long_trang();
    let bo = BoGo::dung(nen, mat, tr, an, dat.khe_cau * r);
    let trung = nhom_trung(&nen.dinh, &bo.dong);
    let kin = Kin::moi(nen, mat, tr, an, truoc);
    let cg = ChongGian::moi(&nen.dinh, &bo.tam, &bo.dong, &bo.trai, dat.gian);
    let gian = (dat.gian.0 > 0.0).then_some(&cg);
    let g = Giai { ke: Ke::tu_tam(&bo.tam, nen.dinh.len()), bo: &bo, nen: &nen.dinh, lan: dat.lan * r, so_vong: dat.so_vong, trung, kin: Some(&kin), gian };
    let truoc = ra.sua.len();
    do_.moc("chuẩn bị (bộ gỡ, kề, chống giãn)", ra.sua.len() - truoc);
    // Họ độc lập (hình của họ này chỉ bật ở dáng có núm của nó) giải chung một lượt song song.
    let nut: Vec<NutArkit> = NHIN.iter().chain(&MI).copied().collect();
    let dm = g.giai_nhieu(ra, &nut.iter().flat_map(|&k| ho_bai(&g, ra, MOC_HAM.map(|m| w_cua(&[(k, m)])).to_vec())).collect::<Vec<_>>());
    for (k, dk) in nut.iter().zip(dm.chunks(MOC_HAM.len())) {
        mot_nut(ra, *k, dk, &bo.trai);
    }
    do_.moc("bước 1 núm đơn", ra.sua.len() - truoc);
    let h = them(ra);
    ra.sua.extend(h);
    let cheo = [[NHIN[0], NHIN[2]], [NHIN[0], NHIN[3]], [NHIN[1], NHIN[2]], [NHIN[1], NHIN[3]]];
    let don: Vec<(NutArkit, &[NutArkit])> = MI.iter().flat_map(|&m| NHIN.iter().map(move |h| (m, std::slice::from_ref(h)))).collect();
    let doi: Vec<(NutArkit, &[NutArkit])> = MI.iter().flat_map(|&m| cheo.iter().map(move |c| (m, c.as_slice()))).collect();
    do_.moc("mang theo nhìn (mi_len)", ra.sua.len() - truoc);
    nhom_tich(&g, ra, &don, &bo.trai);
    do_.moc("bước 2 mí × 4 núm nhìn", ra.sua.len() - truoc);
    nhom_tich(&g, ra, &doi, &bo.trai);
    do_.moc("bước 2 mí × 4 chéo", ra.sua.len() - truoc);
    let ws = [w_cua(&[(EyeBlinkLeft, 1.0), (EyeSquintLeft, 1.0)]), w_cua(&[(EyeBlinkLeft, 0.5), (EyeSquintLeft, 1.0)])];
    let d = g.giai(ra, &ws, g.can_chong(ra, &ws));
    if khac_0(&d) {
        ra.sua.extend(hai_ben("mi.tiep.nham_nheo", &[(EyeBlinkLeft, 0.5), (EyeSquintLeft, 1.0)], &d, &bo.trai));
    }
    do_.moc("bước 3 nhắm × nheo", ra.sua.len() - truoc);
    if do_.0.is_some() {
        eprintln!("  mi_tiep: băm hình {:016x}", bam_hinh(&ra.sua[truoc..]));
    }
    ra.sua.len() - truoc
}


#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn doc_noi_suy_tuyen_tinh() {
        // Hàm ghép từ hệ số dốc phải trùng nội suy tuyến tính từng đoạn qua (0, 0) và các mốc, mọi w.
        let moc = MOC_HAM;
        let y = [0.3f32, -1.0, 2.0, 0.5];
        let he = he_doc(&moc, 1);
        let c: Vec<f32> = he.iter().map(|h| h.iter().zip(&y).map(|(a, b)| a * b).sum()).collect();
        for k in 0..=40 {
            let w = k as f32 / 40.0;
            let f: f32 = c.iter().zip(&moc).map(|(c, m)| c * (w / m).clamp(0.0, 1.0)).sum();
            let (x0, y0, x1, y1) = (0..4).find(|&i| w <= moc[i]).map_or((0.75, y[2], 1.0, y[3]), |i| if i == 0 { (0.0, 0.0, moc[0], y[0]) } else { (moc[i - 1], y[i - 1], moc[i], y[i]) });
            let l = y0 + (y1 - y0) * (w - x0) / (x1 - x0);
            assert!((f - l).abs() < 1e-4, "w {w}: {f} ≠ {l}");
        }
        // h = 2 qua hai mốc: đúng ở mốc.
        let hb = he_doc(&MUC, 2);
        for (i, x) in MUC.iter().enumerate() {
            for a in 0..2 {
                let t: f32 = (0..2).map(|b| hb[b][a] * (x / MUC[b]).min(1.0).powi(2)).sum();
                assert!((t - f32::from(u8::from(a == i))).abs() < 1e-5);
            }
        }
    }
}
