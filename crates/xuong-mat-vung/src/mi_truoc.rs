//! Hình sửa NHẮM KÍN cho DA MẶT TRƯỚC (MAT-5.2), kích tuyến tính bằng blink. Góc khép theo cột (`mi_truong`)
//! đủ cho mép NGOÀI hai mí gặp nhau về góc ngẩng, nhưng ở khoé hai mép nằm ở hai bán kính khác nhau, hoặc da mí
//! lún sẵn trong nhãn cầu, nên nhìn dọc trục mắt vẫn thấy nhãn cầu. Quay CẢ cột thêm thì phần nêm sâu của khoé
//! cắt qua nhau (da–da). Luật: chỉ DA MẶT TRƯỚC (đỉnh nhìn thấy dọc trục mắt ở dáng nhắm; không lớp lót, không
//! nêm sâu) được dời thêm, lượng theo cột x đo bằng `mi_khe`:
//! - khe giữa hai mép: mí có mép ở bán kính LỚN hơn (nằm ngoài) quay thêm quanh tâm mắt về phía mí kia — nó
//!   lướt qua TRƯỚC mép kia nên không cắt; góc thêm = khe / độ sâu của mép;
//! - nhãn cầu lồi qua da mí ngay sau khe (da lún, lồi < `lun`): đẩy da mí đó RA theo bán kính y–z.
//! Lặp đo–dời tới kín. Đo trên mắt trái; bên phải lấy trọng số mặt trước của cặp gương (đối xứng).

use crate::kieu::{NutArkit, RaVung, Vec3};
use crate::mi_khe::{do_khe_nho, khung, DiemDa, Khe, NhoKhe};
use crate::mi_sua::dang_xuong;
use crate::mi_truong::TruongMi;
use crate::nhan_cau_hinh::MatCau;
use crate::vung_chung::{hinh_sua, NenVung};
use glam::Quat;
use o2::{trung, O2};
use xuong_mat::kieu::HinhSua;

mod o2;

/// Tham số (độ dài × bán kính lòng trắng).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DatTruoc {
    pub so_vong: usize,
    /// Hệ số bước (> 1: vượt nhẹ cho hội tụ nhanh).
    pub vuot: f32,
    /// Khe còn chấp nhận (× r).
    pub dung: f32,
    /// Nhãn cầu lồi qua da ít hơn ngần này (× r) thì coi là da lún (đẩy da ra), nhiều hơn là khe giữa hai mép.
    pub lun: f32,
    /// Bán kính làm mịn lượng dời theo x (× r).
    pub min: f32,
}

impl Default for DatTruoc {
    fn default() -> Self {
        DatTruoc { so_vong: 16, vuot: 1.0, dung: 4e-3, lun: 0.05, min: 0.02 }
    }
}

/// Trọng số mặt trước (0..1) của đỉnh dải mí bên trái: tia từ đỉnh về phía người nhìn không trúng da nào,
/// rồi trung bình 1 vòng kề hai lượt để chuyển tiếp mềm.
fn mat_truoc(dang: &[Vec3], da: &[[u32; 3]], tr: &TruongMi, an: &[bool], toi: Vec3) -> Vec<f32> {
    let n = dang.len().min(tr.dai.len());
    let trai = |i: usize| matches!(tr.dai[i], Some((_, 0, _, _))) && !an.get(i).copied().unwrap_or(false);
    let tg: Vec<([Vec3; 3], [u32; 3])> = da.iter().map(|t| (t.map(|i| dang[i as usize]), *t)).collect();
    let o = O2::dung(&tg.iter().map(|x| x.0).collect::<Vec<_>>(), toi);
    let mut w: Vec<f32> = (0..n).map(|i| {
        if !trai(i) {
            return 0.0;
        }
        let p = dang[i];
        let che = o.quanh(p).iter().any(|&k| !tg[k as usize].1.contains(&(i as u32)) && trung(p, toi, tg[k as usize].0));
        if che { 0.0 } else { 1.0 }
    }).collect();
    let mut ke: Vec<Vec<u32>> = vec![Vec::new(); n];
    for t in da {
        for e in 0..3 {
            let (a, b) = (t[e] as usize, t[(e + 1) % 3] as usize);
            if a < n && b < n && (trai(a) || trai(b)) {
                ke[a].push(b as u32);
                ke[b].push(a as u32);
            }
        }
    }
    for _ in 0..2 {
        let cu = w.clone();
        for i in (0..n).filter(|&i| trai(i)) {
            w[i] = (cu[i] + ke[i].iter().map(|&j| cu[j as usize]).sum::<f32>()) / (1 + ke[i].len()) as f32;
        }
    }
    w
}


/// Mí (0 trên / 1 dưới) của tam giác da theo đa số đỉnh trong dải; None = ngoài dải.
fn mi_cua(t: [u32; 3], tr: &TruongMi) -> Option<u8> {
    let m: Vec<u8> = t.iter().filter_map(|&i| tr.dai.get(i as usize).copied().flatten().map(|h| h.0)).collect();
    (!m.is_empty()).then(|| u8::from(m.iter().filter(|&&x| x == 1).count() * 2 > m.len()))
}

/// Lượng thêm cho khe `k`: (bảng, giá trị) — bảng = 2·mí + loại (0 đẩy ra theo bán kính, 1 quay thêm).
fn tang(k: &Khe, da: &[[u32; 3]], tr: &TruongMi, r: f32, dat: &DatTruoc) -> Option<(usize, f32)> {
    let ban_kinh = |d: &DiemDa| (d.v * d.v + d.w * d.w).sqrt().max(1e-9);
    let mi = |d: Option<DiemDa>| d.and_then(|d| mi_cua(da[d.tam], tr));
    if let (Some(t), Some(d), Some(0), Some(1)) = (k.tren, k.duoi, mi(k.tren), mi(k.duoi)) {
        let ngoai = if ban_kinh(&t) >= ban_kinh(&d) { t } else { d };
        let m = usize::from(ban_kinh(&t) < ban_kinh(&d));
        return Some((2 * m + 1, dat.vuot * k.dai / ngoai.w.max(0.3 * ban_kinh(&ngoai))));
    }
    let s = k.sau.filter(|_| k.loi < dat.lun * r)?;
    Some((2 * mi(Some(s))? as usize, dat.vuot * k.loi / (s.w / ban_kinh(&s)).max(0.3)))
}

/// Làm mịn hộp bán kính `k` ô, giữ ≥ gốc.
fn min_hop(a: &[f32], k: usize) -> Vec<f32> {
    (0..a.len()).map(|i| {
        let (lo, hi) = (i.saturating_sub(k), (i + k).min(a.len().saturating_sub(1)));
        (a[lo..=hi].iter().sum::<f32>() / (hi - lo + 1) as f32).max(a[i])
    }).collect()
}

/// Dời từng đỉnh (cả hai bên) theo 4 bảng: trọng số mặt trước × g × lượng(x); quay quanh trục X qua tâm mắt
/// (mí trên xuống, mí dưới lên) rồi đẩy ra theo bán kính y–z.
fn doi(dang: &[Vec3], nen: &NenVung, tr: &TruongMi, truoc: &[f32], mat: &[MatCau; 2], bang: &[Vec<f32>; 4]) -> [Vec<Vec3>; 2] {
    let mut d = [vec![Vec3::ZERO; dang.len()], vec![Vec3::ZERO; dang.len()]];
    let tra = |b: &[f32], x: f32| {
        let t = ((x - tr.x0) / TruongMi::BUOC).clamp(0.0, (b.len() - 1) as f32);
        let k = (t.floor() as usize).min(b.len().saturating_sub(2));
        let s = t - k as f32;
        b[k] * (1.0 - s) + b.get(k + 1).copied().unwrap_or(0.0) * s
    };
    for i in 0..dang.len().min(tr.dai.len()) {
        let Some((m, ben, g, x)) = tr.dai[i] else { continue };
        let k = if ben == 0 { truoc[i] } else { nen.cap.get(i).copied().flatten().map_or(0.0, |j| truoc.get(j as usize).copied().unwrap_or(0.0)) } * g;
        if k <= 0.0 {
            continue;
        }
        let (ra, quay) = (k * tra(&bang[2 * m as usize], x), k * tra(&bang[2 * m as usize + 1], x));
        let c = mat[ben as usize].tam;
        let p = Quat::from_rotation_x(if m == 0 { quay } else { -quay }) * (dang[i] - c);
        d[ben as usize][i] = p + Vec3::new(0.0, p.y, p.z).normalize_or_zero() * ra + c - dang[i];
    }
    d
}

/// Hai hình sửa `mi.truoc.L/R` (kích bằng blink L/R). `ra` = xương vùng mí đã có phần đẩy ra; `an` = `khuat`.
pub fn sua_truoc(ra: &RaVung, nen: &NenVung, mat: &[MatCau; 2], tr: &TruongMi, an: &[bool], dat: &DatTruoc) -> Vec<HinhSua> {
    let mut w = [0.0f32; 52];
    w[NutArkit::EyeBlinkLeft.chi_so()] = 1.0;
    w[NutArkit::EyeBlinkRight.chi_so()] = 1.0;
    let [l, p] = khep(&dang_xuong(ra, &nen.dinh, &w), nen, mat, tr, an, dat);
    vec![hinh_sua("mi.truoc.L".into(), NutArkit::EyeBlinkLeft, &l), hinh_sua("mi.truoc.R".into(), NutArkit::EyeBlinkRight, &p)]
}

/// Delta (trái, phải) khép kín khe nhìn dọc trục mắt trên dáng nhắm `goc` (mọi đỉnh, gồm cả lưới mắt ở vị trí của dáng).
pub fn khep(goc: &[Vec3], nen: &NenVung, mat: &[MatCau; 2], tr: &TruongMi, an: &[bool], dat: &DatTruoc) -> [Vec<Vec3>; 2] {
    khep_da(goc, &da_gan(nen, mat), nen, mat, tr, an, dat, &mut None)
}

/// Tam giác da gần mắt trái (trong 2 × bán kính lớn nhất của nhãn cầu) — tĩnh, dựng một lần cho mọi lần `khep_da`.
pub fn da_gan(nen: &NenVung, mat: &[MatCau; 2]) -> Vec<[u32; 3]> {
    let gan = 2.0 * mat[0].r_lon_nhat();
    nen.tam.iter().filter(|t| t.iter().any(|&i| nen.dinh[i as usize].distance(mat[0].tam) < gan)).copied().collect()
}

/// Như `khep` với tập da gần mắt `da` (= `da_gan`) dựng sẵn; `nho` = nhớ đo khe giữa các lần gọi (`mi_khe::NhoKhe`).
#[allow(clippy::too_many_arguments)]
pub fn khep_da(goc: &[Vec3], da: &[[u32; 3]], nen: &NenVung, mat: &[MatCau; 2], tr: &TruongMi, an: &[bool], dat: &DatTruoc, nho: &mut Option<NhoKhe>) -> [Vec<Vec3>; 2] {
    let r = mat[0].r_long_trang();
    let truoc = mat_truoc(goc, da, tr, an, khung(&mat[0]).1);
    let k_min = (dat.min * r / TruongMi::BUOC).round() as usize;
    let mut bang: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0f32; tr.so_cot]);
    let mut d = doi(goc, nen, tr, &truoc, mat, &bang);
    for _ in 0..dat.so_vong {
        let dang: Vec<Vec3> = goc.iter().zip(&d[0]).map(|(p, q)| *p + *q).collect();
        let khe = do_khe_nho(&dang, da, &mat[0], (tr.x0, TruongMi::BUOC, tr.so_cot), nho);
        if khe.iter().all(|k| k.dai <= dat.dung * r) {
            break;
        }
        let mut them: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0f32; tr.so_cot]);
        for k in khe.iter().filter(|k| k.dai > dat.dung * r) {
            if let Some((b, l)) = tang(k, da, tr, r, dat) {
                them[b][k.cot] = them[b][k.cot].max(l);
            }
        }
        for (t, b) in them.iter().zip(bang.iter_mut()) {
            min_hop(t, k_min).iter().zip(b.iter_mut()).for_each(|(t, b)| *b += t);
        }
        d = doi(goc, nen, tr, &truoc, mat, &bang);
    }
    d
}