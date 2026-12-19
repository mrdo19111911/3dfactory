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
use crate::mi_tiep::{nhom_trung, Bai, Giai, CAP_NUT};
use crate::mi_truoc::DatTruoc;
use crate::mi_truong::TruongMi;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::{hinh_sua, NenVung};
use xuong_mat::kieu::HinhSua;
use xuong_mat_hinh::kieu::Ke;
use NutArkit::*;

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

/// Hệ số DỐC qua mốc: hàm cơ sở g_a(x) = clamp(x / moc_a, 0, 1)^h — đúng kích hoạt của hình kích bằng (núm, moc_a)
/// lặp h lần (`tron::kich_hoat` là tích các dốc). Trả H[a][i]: hệ số của g_a = Σ_i H[a][i] · giá trị ở mốc i.
/// h = 1: hàm ghép là nội suy TUYẾN TÍNH TỪNG ĐOẠN qua (0, 0) và các mốc (giữa hai mốc kề = tổ hợp lồi của hai giá
/// trị mốc: không vọt, hệ số cỡ hiệu hai mốc). h = 2 (núm nhìn chéo, hai núm cùng mức) với hai mốc: vẫn là tổ hợp
/// lồi theo tham số đổi biến đơn điệu.
fn he_doc(moc: &[f32], h: i32) -> Vec<Vec<f32>> {
    let n = moc.len();
    nghich((0..n).map(|i| (0..n).map(|a| f64::from((moc[i] / moc[a]).min(1.0)).powi(h)).collect()).collect())
}

/// Tổ hợp Σ_i he[i] · d[i].
fn to_hop(he: &[f32], d: &[Vec<Vec3>]) -> Vec<Vec3> {
    let n = d.first().map_or(0, Vec::len);
    (0..n).map(|v| he.iter().zip(d).map(|(k, x)| x[v] * *k).sum()).collect()
}

/// Nghịch đảo ma trận vuông nhỏ (Gauss–Jordan f64 chọn trụ): kết quả [a][i] với m[i][a].
fn nghich(g: Vec<Vec<f64>>) -> Vec<Vec<f32>> {
    let n = g.len();
    let mut m: Vec<Vec<f64>> = g.into_iter().enumerate().map(|(i, r)| r.into_iter().chain((0..n).map(|k| f64::from(u8::from(k == i)))).collect()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())).unwrap_or(c);
        m.swap(c, p);
        let t = m[c][c];
        m[c].iter_mut().for_each(|v| *v /= t);
        for r in (0..n).filter(|&r| r != c) {
            let k = m[r][c];
            let hang = m[c].clone();
            m[r].iter_mut().zip(hang).for_each(|(v, h)| *v -= k * h);
        }
    }
    (0..n).map(|a| (0..n).map(|i| m[a][n + i] as f32).collect()).collect()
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
/// Mốc mí của lưới tích (bước 2): nhắm (khép kín ở blink = 1 làm phần sửa đổi nhanh ở cuối) dày hơn ở nửa trên;
/// nheo / mở to hai mốc (ít sửa, giữ số hình).
fn moc_mi(mi: NutArkit) -> &'static [f32] {
    if mi == EyeBlinkLeft { &MOC_HAM } else { &[0.5, 1.0] }
}

/// Các mốc `ws` của MỘT họ (ghép chung qua mốc) thành bài một dáng; cờ chống giãn chung cho cả họ.
fn ho_bai(g: &Giai, ra: &RaVung, ws: Vec<TrongNut>) -> Vec<Bai> {
    let mem = g.can_chong(ra, &ws);
    ws.into_iter().map(|w| (vec![w], mem)).collect()
}

/// Bước 2 cho một nhóm họ ĐỘC LẬP (mí, hướng nhìn): giải mọi điểm lưới cùng lúc (song song), rồi ghép từng họ.
fn nhom_tich(g: &Giai, ra: &mut RaVung, ho: &[(NutArkit, &[NutArkit])], trai: &[bool]) {
    let bai: Vec<Bai> = ho
        .iter()
        .flat_map(|&(mi, huong)| ho_bai(g, ra, MUC.iter().flat_map(|&k| moc_mi(mi).iter().map(move |&a| w_cua(&[vec![(mi, a)], huong.iter().map(|&h| (h, k)).collect()].concat()))).collect()))
        .collect();
    let mut phang = g.giai_nhieu(ra, &bai).into_iter();
    for &(mi, huong) in ho {
        // r[j][i]: mức nhìn j, mốc mí i.
        let r: Vec<Vec<Vec<Vec3>>> = MUC.iter().map(|_| phang.by_ref().take(moc_mi(mi).len()).collect()).collect();
        tich(ra, mi, huong, &r, trai);
    }
}

/// Bước 2: tích TENSOR dốc (mí: tuyến tính từng đoạn qua `moc_mi`) × (nhìn: dốc^h qua mức `MUC`, h = số núm nhìn
/// cùng mức) cho núm mí `mi` × hướng nhìn `huong`, từ delta ở lưới `r` — song tuyến tính trên mỗi ô lưới (tổ hợp lồi
/// bốn góc), đúng ở mọi điểm lưới.
fn tich(ra: &mut RaVung, mi: NutArkit, huong: &[NutArkit], r: &[Vec<Vec<Vec3>>], trai: &[bool]) {
    if !r.iter().flatten().any(|d| khac_0(d)) {
        return;
    }
    let moc = moc_mi(mi);
    let ha = he_doc(moc, 1);
    let hb = he_doc(&MUC, huong.len() as i32);
    // p[j][a]: hệ số mí a ở mức nhìn j.
    let p: Vec<Vec<Vec<Vec3>>> = r.iter().map(|rj| ha.iter().map(|he| to_hop(he, rj)).collect()).collect();
    let ten = huong.iter().map(|k| k.ten()).collect::<Vec<_>>().join("_");
    for a in 0..moc.len() {
        let pa: Vec<Vec<Vec3>> = p.iter().map(|pj| pj[a].clone()).collect();
        for (b, he) in hb.iter().enumerate() {
            let kich: Vec<(NutArkit, f32)> = std::iter::once((mi, moc[a])).chain(huong.iter().map(|&k| (k, MUC[b]))).collect();
            ra.sua.extend(hai_ben(&format!("mi.tiep.{}.{ten}.{}{}", mi.ten(), a + 1, b + 1), &kich, &to_hop(he, &pa), trai));
        }
    }
}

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

/// Băm FNV-1a theo bit (tên, kích, chỉ số, delta) — so trùng bit trước/sau khi tối ưu tốc độ.
fn bam_hinh(sua: &[HinhSua]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut an = |x: u32| {
        for b in x.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for s in sua {
        s.ten.bytes().for_each(|b| an(u32::from(b)));
        s.kich.iter().for_each(|(n, m)| {
            an(n.chi_so() as u32);
            an(m.to_bits());
        });
        s.hinh.chi_so.iter().for_each(|&i| an(i));
        s.hinh.delta_khung.iter().flat_map(|d| d.iter()).for_each(|x| an(x.to_bits()));
    }
    h
}

/// Đo thời gian từng khâu (in khi có biến môi trường `XUONG_MI_DO`).
struct Do(Option<std::time::Instant>);

impl Do {
    fn moi() -> Do {
        Do(std::env::var_os("XUONG_MI_DO").map(|_| std::time::Instant::now()))
    }
    fn moc(&mut self, ten: &str, so_hinh: usize) {
        if let Some(t) = self.0 {
            eprintln!("  mi_tiep: {ten}: {:.1} ms (cộng dồn {so_hinh} hình)", t.elapsed().as_secs_f64() * 1e3);
            self.0 = Some(std::time::Instant::now());
        }
    }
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
