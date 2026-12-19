//! Lõi sinh hình sửa phối hợp theo mốc lưới (MAT-6.3), tách khỏi mặt ghép để chạy nhanh và song song:
//! - `chuan_bi`: dáng mọi điểm lưới (và dáng chỉ-nhóm-A / chỉ-nhóm-B → trần giãn kế thừa) tính MỘT lần bằng hàm dáng;
//! - `sinh_tu_dau_vao`: thuần (không gọi lại hàm dáng). Dáng điểm lưới nhớ trong `TrangThai`; ứng viên mới chỉ đo lại
//!   các điểm có kích ≠ 0 và chỉ phần chạm đỉnh hình dời (`BoDoPhoi::cap_nhat`) — cộng delta × kích đúng thứ tự như
//!   `MatGhep::dang_vao` nên trùng từng bit với trộn lại;
//! - `sinh_nhieu`: chuẩn bị tuần tự (mặt ghép không `Sync`), sinh song song theo combo (mỗi combo một luồng, tất định).
//! Lưới: dày (`diem_luoi_day`) — sinh và kiểm ở mọi điểm, kể cả trung gian; luật nhận xét cả lưới dày, độ sâu từng
//! điểm so ĐẦU VÀO (`khong_te_hon`). Ứng viên như trước (xem `phoi_luoi`).

use crate::kieu::{CapLech, HinhKhung, HinhSua, NutArkit, Vec3};
use crate::phoi_do::BoDoPhoi;
use crate::phoi_ghep::{trong_so_doi, MatGhep};
use crate::phoi_kieu::{DoPhoiHop, ThamSoPhoiHop};
use crate::phoi_luoi::{diem_luoi_day, nhom_a, DiemLuoi, HamDang};
use crate::phoi_sua::sua_dang_combo_cap;
use crate::phoi_trang::TrangThai;
use std::collections::BTreeMap;
use xuong_mat::tron::kich_hoat;

/// Số lượt quét lưới (lượt sau sửa tiếp điểm còn hỏng trên dáng đã cộng mọi hình nhận ở lượt trước).
const SO_LUOT: usize = 2;

/// Đầu vào thuần của một combo.
pub struct DauVaoCombo {
    pub ds: Vec<DiemLuoi>,
    /// Dáng mỗi điểm lưới khi chưa có hình phối hợp.
    pub dang: Vec<Vec<Vec3>>,
    /// Trần giãn kế thừa từng cạnh (max dáng chỉ nhóm A / chỉ nhóm B); rỗng nếu combo một nhóm.
    pub ke: Vec<Vec<f32>>,
    pub giu: CapLech,
}

/// Có vi phạm theo lời tiêu chuẩn (cặp thêm sâu > ngưỡng hoặc cạnh > giãn tối đa)?
fn hong(d: &DoPhoiHop) -> bool {
    d.cap_them_sau > 0 || d.so_canh_qua > 0
}

/// Vi phạm của CẢ lưới (nhỏ hơn = tốt hơn): Σ cặp thêm sâu, Σ cạnh quá giãn, Σ phần giãn vượt.
fn vi_pham<'a>(ds: impl Iterator<Item = &'a DoPhoiHop>, gian: f32) -> (usize, usize, f32) {
    ds.fold((0, 0, 0.0), |(a, b, c), d| (a + d.cap_them_sau, b + d.so_canh_qua, c + (d.gian_max - gian).max(0.0)))
}

/// Luật nhận có BIÊN (chống đổi quyết định vì làm tròn): bớt ≥ max(1; 5 %) cặp thêm sâu, hoặc không thêm cặp mà bớt
/// ≥ max(1; 5 %) cạnh quá giãn, hoặc cả hai không tăng mà phần giãn vượt giảm ≥ 5 %.
fn tot_hon(moi: (usize, usize, f32), cu: (usize, usize, f32)) -> bool {
    let bien = |x: usize| (x / 20).max(1);
    moi.0 + bien(cu.0) <= cu.0 || moi.0 <= cu.0 && moi.1 + bien(cu.1) <= cu.1 || moi.0 <= cu.0 && moi.1 <= cu.1 && moi.2 < 0.95 * cu.2
}

/// Không điểm lưới nào tệ hơn ĐẦU VÀO về độ sâu xuyên (tổng cả lưới giảm vẫn có thể đổi lấy một điểm xuyên sâu hơn —
/// đo: combo 18 tổng giảm nhưng sâu nhất 0,707 → 1,212 mm). `goc_mm` = sâu nhất của điểm khi CHƯA có hình phối hợp:
/// - điểm đầu vào đã có cặp > ngưỡng chấm: sâu nhất không được vượt đầu vào (không biên);
/// - điểm đầu vào sạch: không được lên quá ngưỡng chấm (không biên).
/// Gộp: sâu mới ≤ max(đầu vào, ngưỡng). Luật đợt 15 (≤ max(hiện tại, ngưỡng) + khe tách) cho 5 điểm ngoài lưới sâu thêm
/// ≤ 0,024 mm (người kiểm đợt 16) — bỏ: biên cộng dồn qua nhiều hình. SỐ cặp từng điểm không xét ở đây (tổng cả lưới
/// đã xét ở `tot_hon`); giãn không xét theo từng điểm (đo: chặn cả giãn làm combo 4/6 kẹt — bước giữa cần đổi chỗ giãn).
fn khong_te_hon(moi: &DoPhoiHop, goc_mm: f32, ts: &ThamSoPhoiHop) -> bool {
    moi.sau_them_mm <= goc_mm.max(ts.sau_cham * 1e3)
}

/// Dáng các điểm lưới + trần kế thừa, tính một lần bằng `dang`.
pub fn chuan_bi(dang: &HamDang, bo: &BoDoPhoi, ds: &[DiemLuoi], giu: &CapLech) -> DauVaoCombo {
    let la_a = ds.last().map(|d| nhom_a(&d.nut)).unwrap_or_default();
    let co_b = la_a.iter().any(|x| !x);
    let mot = |d: &DiemLuoi, a: bool| -> Vec<(NutArkit, f32)> { d.nut.iter().zip(&la_a).filter(|(_, &x)| x == a).map(|(n, _)| *n).collect() };
    // Dáng chỉ-nhóm-A chỉ phụ thuộc a, chỉ-nhóm-B chỉ phụ thuộc b: nhớ theo (nhóm, bit giá trị) — lưới dày 8 × 8
    // cần 16 dáng thay vì 128.
    let mut nho: BTreeMap<(bool, u32), Vec<f32>> = BTreeMap::new();
    let mut ke = Vec::with_capacity(ds.len());
    for d in ds {
        if !co_b {
            ke.push(Vec::new());
            continue;
        }
        for (nhom, w) in [(true, d.a), (false, d.b)] {
            nho.entry((nhom, w.to_bits())).or_insert_with(|| bo.gian(&dang(&mot(d, nhom), &[])));
        }
        let (ga, gb) = (&nho[&(true, d.a.to_bits())], &nho[&(false, d.b.to_bits())]);
        ke.push(ga.iter().zip(gb).map(|(x, y)| x.max(*y)).collect());
    }
    DauVaoCombo { ds: ds.to_vec(), dang: ds.iter().map(|d| dang(&d.nut, &[])).collect(), ke, giu: giu.clone() }
}

/// Đo lại song song (theo khúc điểm lưới, gộp theo thứ tự → tất định) sau khi cộng `dt` × kích của hình `s`:
/// `None` ở điểm có kích = 0 (không đổi).
fn do_lai(bo: &BoDoPhoi, s: &HinhSua, dt: &[(u32, Vec3)], w: &[[f32; 52]], tt: &[TrangThai], ts: &ThamSoPhoiHop) -> Vec<Option<TrangThai>> {
    let cap: Vec<(&[f32; 52], &TrangThai)> = w.iter().zip(tt).collect();
    song_song(&cap, |(wj, t)| {
        let c = kich_hoat(s, wj);
        (c > 0.0).then(|| bo.cap_nhat(t, dt, c, ts.sau_cham, ts.gian_toi_da))
    })
}

/// Map song song theo khúc (≤ 8 luồng), gộp theo thứ tự → tất định. Luồng hỏng → kết quả ngắn hơn đầu vào (người
/// gọi kiểm độ dài).
fn song_song<T: Sync, R: Send>(x: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let khuc = x.len().div_ceil(8).max(1);
    let f = &f;
    std::thread::scope(|sc| {
        let h: Vec<_> = x.chunks(khuc).map(|c| sc.spawn(move || c.iter().map(f).collect::<Vec<_>>())).collect();
        h.into_iter().flat_map(|x| x.join().unwrap_or_default()).collect()
    })
}

/// Sinh tuần tự trên các điểm (đã xếp thứ tự) — xem đầu tệp.
pub fn sinh_tu_dau_vao(bo: &BoDoPhoi, dong: &[bool], v: &DauVaoCombo, ts: &ThamSoPhoiHop) -> Vec<HinhSua> {
    let Some(cuoi) = v.ds.last() else { return Vec::new() };
    let ts = &ts.cho_combo(&cuoi.nut);
    let ten = cuoi.nut.iter().map(|(n, _)| n.ten()).collect::<Vec<_>>().join("_");
    // Kích hình phối hợp tính trên w SAU núm dẫn xuất (như `BoTron::chay`); mốc kích = w đã đổi ở chính điểm lưới.
    let w: Vec<_> = v.ds.iter().map(|d| trong_so_doi(&d.nut)).collect();
    let mut tt: Vec<TrangThai> = song_song(&v.dang, |p| bo.trang_thai(p.clone(), ts.sau_cham, ts.gian_toi_da));
    if tt.len() != v.dang.len() {
        return Vec::new(); // luồng đo hỏng
    }
    let goc: Vec<f32> = tt.iter().map(|t| t.so.sau_them_mm).collect();
    // Mọi điểm lưới dày theo thứ tự a + b tăng: hình ở điểm trung gian (mốc kích = chính điểm đó, bão hoà phía trên)
    // sinh TRƯỚC hình ở mốc lớn hơn, nên các hình sau bù phần nó đẩy quá ở điểm lớn hơn. Đo 2026-12-12: "thô trước
    // (chỉ mốc), mịn sau" nhanh hơn nhưng trượt combo 4/6 (2,19× / 2,35× ở (1; 0,125)) — hình sinh muộn ở 0,125 bão
    // hoà ở mọi b ≥ 0,125 nên phá các mốc đã đạt và bị luật nhận loại.
    let mut sua: Vec<HinhSua> = Vec::new();
    for luot in 0..SO_LUOT {
        for (k, d) in v.ds.iter().enumerate() {
            if !hong(&tt[k].so) {
                continue;
            }
            let (p, tran) = (&tt[k].dang, &v.ke[k]);
            let cap: Vec<(u32, u32, Vec3)> = v.giu.tren.iter().zip(&v.giu.duoi).filter(|(&a, &b)| (a as usize) < p.len() && (b as usize) < p.len())
                .map(|(&a, &b)| (a, b, p[a as usize] - p[b as usize])).collect();
            // Hai ứng viên: chữa hết (trần chung) rồi, nếu bị loại, chỉ chữa phần vượt mức kế thừa từ núm đơn.
            for (j, tr) in [&[][..], &tran[..]].into_iter().enumerate() {
                if j == 1 && tran.is_empty() {
                    continue;
                }
                let delta = sua_dang_combo_cap(bo, dong, &tt[k].dang, Some(&tt[k].cap), &cap, tr, ts);
                if delta.is_empty() {
                    continue;
                }
                let hinh = HinhKhung { chi_so: delta.iter().map(|x| x.0).collect(), delta_khung: delta.iter().map(|x| x.1.to_array()).collect() };
                let kich = d.nut.iter().map(|&(n, _)| (n, w[k][n.chi_so()])).collect();
                let s = HinhSua { ten: format!("phoi.{ten}@{:.2},{:.2}#{luot}", d.a, d.b), kich, hinh };
                // Gia tăng: chỉ điểm có kích ≠ 0; delta cộng như `dang_vao` (Vec3::from(delta) × kích).
                let dt: Vec<(u32, Vec3)> = s.hinh.chi_so.iter().zip(&s.hinh.delta_khung).map(|(&i, x)| (i, Vec3::from(*x))).collect();
                let moi = do_lai(bo, &s, &dt, &w, &tt, ts);
                if moi.len() != tt.len() {
                    continue; // luồng đo hỏng: bỏ ứng viên
                }
                let vm = vi_pham(moi.iter().zip(&tt).map(|(m, t)| m.as_ref().map_or(&t.so, |x| &x.so)), ts.gian_toi_da);
                let khong_te = moi.iter().zip(&goc).all(|(m, &g)| m.as_ref().is_none_or(|m| khong_te_hon(&m.so, g, ts)));
                if khong_te && tot_hon(vm, vi_pham(tt.iter().map(|t| &t.so), ts.gian_toi_da)) {
                    tt.iter_mut().zip(moi).for_each(|(t, m)| if let Some(m) = m { *t = m });
                    sua.push(s);
                    break;
                }
            }
        }
    }
    sua
}

/// Sinh cho nhiều combo: chuẩn bị tuần tự (mặt ghép không `Sync`), sinh song song mỗi combo một luồng. Thứ tự kết quả
/// theo thứ tự combo; mỗi combo độc lập nên trùng chạy tuần tự.
pub fn sinh_nhieu(mat: &MatGhep, bo: &BoDoPhoi, dong: &[bool], combo: &[(Vec<(NutArkit, f32)>, CapLech)], ts: &ThamSoPhoiHop) -> Vec<Vec<HinhSua>> {
    let dang = |n: &[(NutArkit, f32)], s: &[HinhSua]| mat.dang_doi(n, s);
    let vao: Vec<DauVaoCombo> = combo.iter().map(|(c, g)| chuan_bi(&dang, bo, &diem_luoi_day(c), g)).collect();
    std::thread::scope(|s| {
        let h: Vec<_> = vao.iter().map(|v| s.spawn(move || sinh_tu_dau_vao(bo, dong, v, ts))).collect();
        h.into_iter().map(|x| x.join().unwrap_or_default()).collect()
    })
}
