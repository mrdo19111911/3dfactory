//! Hoạt ảnh glTF → `HoatAnh` lấy mẫu ĐỀU (khung k ở thời điểm đầu + k / fps; fps suy từ bước mốc đều, không
//! thì 30). TRS TUYỆT ĐỐI cục bộ theo kênh; kênh weights → `hinh`. Số khung có TRẦN (lỗi cũ #2): vượt → Err,
//! kiểm TRƯỚC khi cấp phát. STEP/LINEAR nội suy đúng; CUBICSPLINE chỉ đọc giá trị ở mốc (cảnh báo).
use super::hoat_kenh::{doc_kenh, GiaTri, Kenh};
use super::luoi::LuoiDoc;
use super::manh::{tieu, NGAN_SACH};
use super::xuong::KhungDoc;
use super::Tep;
use crate::kieu::{HoatAnh, LoiGlb};
use std::collections::BTreeMap;
use xuong_kieu::kieu::{KenhXuong, Trs};

/// Trần số khung một hoạt ảnh (≈ 55 phút ở 30 fps): vượt nghĩa là file hỏng (mốc lạc, bước cực nhỏ).
pub(crate) const TRAN_KHUNG: usize = 100_000;
/// Trần khung/giây suy từ bước mốc đều.
pub(crate) const TRAN_FPS: f64 = 1000.0;
/// Trần tổng số ô (khung × kênh) của CẢ TỆP (mọi hoạt ảnh cộng dồn), để 100 000 khung × hàng trăm kênh × nhiều
/// hoạt ảnh không ngốn hàng GB.
pub(crate) const TRAN_O: usize = 20_000_000;

/// (thời điểm đầu, fps, số khung). Mốc đều → lấy đúng bước đó (gần số nguyên thì làm tròn); không thì 30 fps.
fn nhip(kenh: &[Kenh]) -> Result<(f32, f32, usize), String> {
    let dau = kenh.iter().map(|k| k.moc[0]).fold(f32::INFINITY, f32::min);
    let cuoi = kenh.iter().map(|k| *k.moc.last().unwrap_or(&0.0)).fold(f32::NEG_INFINITY, f32::max);
    let (mut tong, mut so, mut nho, mut lon) = (0.0f64, 0usize, f64::INFINITY, 0.0f64);
    for d in kenh.iter().flat_map(|k| k.moc.windows(2).map(|c| (c[1] - c[0]) as f64)) {
        (tong, so, nho, lon) = (tong + d, so + 1, nho.min(d), lon.max(d));
    }
    let mut fps = 30.0f64;
    if so > 0 {
        let tb = tong / so as f64;
        if tb > 1e-6 && (lon - tb) <= 1e-3 * tb + 1e-5 && (tb - nho) <= 1e-3 * tb + 1e-5 {
            fps = 1.0 / tb;
            if fps.round() >= 1.0 && (fps - fps.round()).abs() < 0.02 {
                fps = fps.round();
            }
        }
    }
    if !(fps <= TRAN_FPS) {
        return Err(format!("bước giữa các mốc quá nhỏ ({fps:.0} khung/giây, trần {TRAN_FPS})"));
    }
    let so_khung = ((cuoi - dau).max(0.0) as f64 * fps).round() + 1.0;
    if !(so_khung <= TRAN_KHUNG as f64) {
        return Err(format!("cần {so_khung:.0} khung (mốc {dau} s → {cuoi} s, {fps:.2} khung/giây), vượt trần {TRAN_KHUNG}"));
    }
    Ok((dau, fps as f32, so_khung as usize))
}

/// Hai mốc kẹp thời điểm `tg` và tỉ lệ nội suy giữa chúng.
fn kep(moc: &[f32], buoc: bool, tg: f32) -> (usize, usize, f32) {
    let cuoi = moc.len() - 1;
    if !(tg > moc[0]) {
        return (0, 0, 0.0); // kể cả tg NaN
    }
    if tg >= moc[cuoi] {
        return (cuoi, cuoi, 0.0);
    }
    let b = moc.partition_point(|&x| x <= tg).min(cuoi);
    let a = b - 1;
    let rong = moc[b] - moc[a];
    if buoc || rong <= 0.0 {
        return (a, a, 0.0);
    }
    (a, b, (tg - moc[a]) / rong)
}

fn lay_mau<T: Copy>(k: &Kenh, v: &[T], luoi_tg: &[f32], tron: impl Fn(T, T, f32) -> T) -> Vec<T> {
    luoi_tg
        .iter()
        .map(|&tg| {
            let (a, b, u) = kep(&k.moc, k.buoc, tg);
            if a == b { v[a] } else { tron(v[a], v[b], u) }
        })
        .collect()
}

/// Xương có tổ tiên không-joint: nhân biến đổi đó vào từng khung (ra đủ cả t, r, s).
fn nhan_truoc(kx: &mut KenhXuong, k: &KhungDoc, so_khung: usize) {
    let Some(truoc) = k.truoc[kx.xuong] else { return };
    let goc = k.cuc_bo[kx.xuong];
    let (mut t, mut r, mut s) = (vec![], vec![], vec![]);
    for f in 0..so_khung {
        let cb = Trs {
            t: kx.t.as_ref().map_or(goc.t, |v| v[f]),
            r: kx.r.as_ref().map_or(goc.r, |v| v[f]),
            s: kx.s.as_ref().map_or(goc.s, |v| v[f]),
        };
        let moi = Trs::tu_ma_tran(&(truoc * cb.ma_tran()));
        t.push(moi.t);
        r.push(moi.r);
        s.push(moi.s);
    }
    (kx.t, kx.r, kx.s) = (Some(t), Some(r), Some(s));
}

/// Ngân sách còn lại của cả tệp: số ô (khung × kênh) lấy mẫu, và số phần tử accessor mốc/giá trị được đọc.
struct NganSach {
    o: usize,
    phan_tu: usize,
}

fn mot_hoat_anh(t: &Tep, k: &KhungDoc, l: &LuoiDoc, a: &gltf::Animation, canh_bao: &mut Vec<String>, ns: &mut NganSach) -> Result<HoatAnh, String> {
    let ten = a.name().map(str::to_owned).unwrap_or_else(|| format!("hoat_anh_{}", a.index()));
    let mut kenh: Vec<Kenh> = Vec::new();
    for c in a.channels() {
        // Nhiều kênh dùng chung accessor lớn (thưa, không view) nhân bộ nhớ theo số kênh: tính từng lượt đọc.
        tieu(&mut ns.phan_tu, c.sampler().input().count().saturating_add(c.sampler().output().count()))?;
        match doc_kenh(t, &c) {
            Ok(kn) => kenh.push(kn),
            Err(e) => canh_bao.push(format!("hoạt ảnh '{ten}' kênh {}: {e}, bỏ qua", c.index())),
        }
    }
    if kenh.iter().any(|kn| kn.bac_ba) {
        canh_bao.push(format!("hoạt ảnh '{ten}': CUBICSPLINE — chỉ đọc giá trị ở mốc, nội suy tuyến tính"));
    }
    if kenh.is_empty() {
        return Ok(HoatAnh { ten, fps: 30.0, so_khung: 0, kenh: vec![], hinh: vec![] });
    }
    let (dau, fps, so_khung) = nhip(&kenh).map_err(|e| format!("hoạt ảnh '{ten}': {e}"))?;
    let o = so_khung.saturating_mul(kenh.len());
    ns.o = ns.o.checked_sub(o).ok_or_else(|| format!("hoạt ảnh '{ten}': {so_khung} khung × {} kênh làm tổng cả tệp vượt trần {TRAN_O} ô", kenh.len()))?;
    let luoi_tg: Vec<f32> = (0..so_khung).map(|f| dau + f as f32 / fps).collect();
    let mut theo_xuong: BTreeMap<usize, KenhXuong> = BTreeMap::new();
    let mut hinh: Vec<(usize, Vec<f32>)> = Vec::new();
    let mut bo_qua = 0usize;
    for kn in &kenh {
        if let GiaTri::NutGat { gt, so } = &kn.gt {
            let luoi = t.tai_lieu.nodes().nth(kn.nut).and_then(|n| n.mesh()).map(|m| m.index());
            let Some(bang) = luoi.and_then(|m| l.hinh_cua_luoi.get(&m)) else {
                bo_qua += 1;
                continue;
            };
            for (j, &h) in bang.iter().enumerate().take(*so) {
                let cot: Vec<f32> = gt.iter().skip(j).step_by(*so).copied().collect();
                let mau = lay_mau(kn, &cot, &luoi_tg, |x, y, u| x + (y - x) * u);
                hinh.retain(|(cu, _)| *cu != h);
                hinh.push((h, mau));
            }
            continue;
        }
        let Some(x) = k.xuong_cua_nut.get(kn.nut).copied().flatten() else {
            bo_qua += 1;
            continue;
        };
        let kx = theo_xuong.entry(x).or_insert(KenhXuong { xuong: x, t: None, r: None, s: None });
        match &kn.gt {
            GiaTri::Doi(v) => kx.t = Some(lay_mau(kn, v, &luoi_tg, |x, y, u| x.lerp(y, u))),
            GiaTri::Co(v) => kx.s = Some(lay_mau(kn, v, &luoi_tg, |x, y, u| x.lerp(y, u))),
            GiaTri::Xoay(v) => kx.r = Some(lay_mau(kn, v, &luoi_tg, |x, y, u| x.slerp(y, u).normalize())),
            GiaTri::NutGat { .. } => {}
        }
    }
    if bo_qua > 0 {
        canh_bao.push(format!("hoạt ảnh '{ten}': {bo_qua} kênh trỏ nút không phải xương/lưới có nút gạt, bỏ qua"));
    }
    let mut kenh_ra: Vec<KenhXuong> = theo_xuong.into_values().collect();
    kenh_ra.iter_mut().for_each(|kx| nhan_truoc(kx, k, so_khung));
    hinh.sort_by_key(|(h, _)| *h);
    Ok(HoatAnh { ten, fps, so_khung, kenh: kenh_ra, hinh })
}

pub(crate) fn doc_hoat_anh(t: &Tep, k: &KhungDoc, l: &LuoiDoc, canh_bao: &mut Vec<String>) -> Result<Vec<HoatAnh>, LoiGlb> {
    let mut ns = NganSach { o: TRAN_O, phan_tu: NGAN_SACH };
    t.tai_lieu.animations().map(|a| mot_hoat_anh(t, k, l, &a, canh_bao, &mut ns).map_err(LoiGlb::QuaLon)).collect()
}
