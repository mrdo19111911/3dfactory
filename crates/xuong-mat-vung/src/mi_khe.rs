//! Đo KHE NHẮM nhìn dọc trục mắt (MAT-5.2), dùng khi dựng vùng mí (`mi_truoc`): lát lưới đã đặt dáng bằng các
//! mặt x = const (cột của bảng góc khép), chiếu dọc hướng nhìn nghỉ của mắt (bỏ thành phần x), z-buffer một
//! chiều cho da và nhãn cầu; đoạn nhãn cầu đứng trước mọi da là khe. Mỗi khe trả kèm tam giác da ngay trên,
//! ngay dưới và ngay sau nó (để biết mí nào phải dời). Độ phân giải theo cỡ mắt (`SO_MAU` mẫu trên đường kính).

use crate::kieu::Vec3;
use crate::nhan_cau_hinh::MatCau;

/// Số mẫu dọc cột trên đường kính nhãn cầu.
const SO_MAU: usize = 1024;

/// Điểm da trên mặt cắt: tam giác (chỉ số trong danh sách `da`), (lên, tới người nhìn) so với tâm mắt.
#[derive(Clone, Copy, Debug)]
pub struct DiemDa {
    pub tam: usize,
    pub v: f32,
    pub w: f32,
}

/// Một khe ở cột `cot`: độ dài (m), da ngay trên / dưới / sau đoạn khe, nhãn cầu trước da sau bao nhiêu (m).
#[derive(Clone, Copy, Debug)]
pub struct Khe {
    pub cot: usize,
    pub dai: f32,
    pub tren: Option<DiemDa>,
    pub duoi: Option<DiemDa>,
    pub sau: Option<DiemDa>,
    pub loi: f32,
}

/// Khung chiếu của mắt: (lên, tới người nhìn), cả hai vuông góc trục X.
pub fn khung(mat: &MatCau) -> (Vec3, Vec3) {
    let toi = Vec3::new(0.0, mat.truc.y, mat.truc.z).try_normalize().unwrap_or(Vec3::Z);
    (toi.cross(Vec3::X), toi)
}

/// Vẽ lát tam giác `p` tại mặt x vào `buf` (giữ w lớn nhất, kèm mã `id`), chỉ các mẫu trong `[cat.0, cat.1)`; `cham`
/// nới theo khoảng mẫu đã chạm.
#[allow(clippy::too_many_arguments)]
fn ve(p: [Vec3; 3], x: f32, c: Vec3, (len, toi): (Vec3, Vec3), r: f32, id: usize, buf: &mut [(f32, usize)], (cat, cham): ((usize, usize), &mut (usize, usize))) {
    let mut q = [(0.0f32, 0.0f32); 2];
    let mut so = 0;
    for e in 0..3 {
        let (a, b) = (p[e], p[(e + 1) % 3]);
        if (a.x - x) * (b.x - x) > 0.0 || a.x == b.x || so == 2 {
            continue;
        }
        let m = a + (b - a) * ((x - a.x) / (b.x - a.x)) - c;
        q[so] = (m.dot(len), m.dot(toi));
        so += 1;
    }
    if so < 2 {
        return;
    }
    let ((v0, w0), (v1, w1)) = if q[0].0 <= q[1].0 { (q[0], q[1]) } else { (q[1], q[0]) };
    let buoc = 2.0 * r / SO_MAU as f32;
    let (i0, i1) = (((v0 + r) / buoc).ceil().max(0.0), ((v1 + r) / buoc).floor());
    if i1 < i0 {
        return;
    }
    let (a, b) = ((i0 as usize).max(cat.0), (i1 as usize).min(SO_MAU - 1).min(cat.1.saturating_sub(1)));
    if a > b || cat.0 >= cat.1 {
        return;
    }
    *cham = (cham.0.min(a), cham.1.max(b + 1));
    for i in a..=b {
        let v = -r + i as f32 * buoc;
        let w = if v1 > v0 { w0 + (w1 - w0) * (v - v0) / (v1 - v0) } else { w0.max(w1) };
        if w > buf[i].0 {
            buf[i] = (w, id);
        }
    }
}

/// Tam giác đã đặt dáng + khoảng x.
type TamX = ([Vec3; 3], f32, f32);

/// Dữ liệu chung của một lần đo khe.
struct Do<'a> {
    c: Vec3,
    kh: (Vec3, Vec3),
    r: f32,
    tda: &'a [TamX],
    tmat: &'a [TamX],
    cda: &'a [Vec<u32>],
    cmat: &'a [Vec<u32>],
}

impl Do<'_> {
    /// Khe ở cột `k` (mặt x); `bd`, `bm` = bộ đệm da / mắt đang rỗng, trả về rỗng khi xong.
    fn cot(&self, k: usize, x: f32, bd: &mut [(f32, usize)], bm: &mut [(f32, usize)], ra: &mut Vec<Khe>) {
        let (r, rong) = (self.r, (f32::MIN, usize::MAX));
        let buoc = 2.0 * r / SO_MAU as f32;
        // Nhãn cầu trước; da chỉ cần ở khoảng mắt có vẽ ± 1 mẫu (khe, mép trên/dưới) — z-buffer từng mẫu độc lập nên
        // cùng kết quả với vẽ cả cột.
        let (mut chm, mut chd) = ((SO_MAU, 0usize), (SO_MAU, 0usize));
        for &id in &self.cmat[k] {
            ve(self.tmat[id as usize].0, x, self.c, self.kh, r, id as usize, bm, ((0, SO_MAU), &mut chm));
        }
        if chm.0 < chm.1 {
            let cat = (chm.0.saturating_sub(1), (chm.1 + 1).min(SO_MAU));
            for &id in &self.cda[k] {
                ve(self.tda[id as usize].0, x, self.c, self.kh, r, id as usize, bd, (cat, &mut chd));
            }
        }
        let thay = |i: usize| bm[i].0 > f32::MIN && bm[i].0 > bd[i].0;
        let diem = |i: usize| (bd[i].1 != usize::MAX).then(|| DiemDa { tam: bd[i].1, v: -r + i as f32 * buoc, w: bd[i].0 });
        let mut i = chm.0;
        while i < chm.1 {
            if !thay(i) {
                i += 1;
                continue;
            }
            let dau = i;
            while i < SO_MAU && thay(i) {
                i += 1;
            }
            let (giua, loi) = (dau + (i - dau) / 2, (dau..i).map(|j| bm[j].0 - bd[j].0).fold(0.0f32, f32::max));
            let duoi = if dau > 0 { diem(dau - 1) } else { None };
            ra.push(Khe { cot: k, dai: (i - dau) as f32 * buoc, tren: if i < SO_MAU { diem(i) } else { None }, duoi, sau: diem(giua), loi });
        }
        for (buf, ch) in [(bd, chd), (bm, chm)] {
            if ch.0 < ch.1 {
                buf[ch.0..ch.1].fill(rong);
            }
        }
    }
}

/// Các khe của mắt `mat` trên lưới `dinh`, ở các cột `x0 + k · buoc_x`, k < `so`; `da` = tam giác da gần mắt.
pub fn do_khe(dinh: &[Vec3], da: &[[u32; 3]], mat: &MatCau, cot: (f32, f32, usize)) -> Vec<Khe> {
    do_khe_nho(dinh, da, mat, cot, &mut None)
}

/// Nhớ lần đo trước (cùng `da`, `mat`, cột): vị trí tam giác và khe từng cột. Cột mà mọi tam giác của nó giữ nguyên vị
/// trí cho đúng khe cũ (mỗi cột chỉ phụ thuộc tam giác của nó) — trùng bit với đo lại.
#[derive(Default)]
pub struct NhoKhe {
    tda: Vec<[Vec3; 3]>,
    tmat: Vec<[Vec3; 3]>,
    cot: Vec<Vec<Khe>>,
}

/// Như `do_khe`, đo lại chỉ các cột có tam giác đã dời so với `nho` (rồi cập nhật `nho`).
pub fn do_khe_nho(dinh: &[Vec3], da: &[[u32; 3]], mat: &MatCau, (x0, buoc_x, so): (f32, f32, usize), nho: &mut Option<NhoKhe>) -> Vec<Khe> {
    let lay = |ds: &[[u32; 3]]| -> Vec<TamX> {
        ds.iter().map(|t| {
            let p = t.map(|i| dinh[i as usize]);
            let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.x), b.max(v.x)));
            (p, lo, hi)
        }).collect()
    };
    let (tda, tmat) = (lay(da), lay(&mat.tam_giac));
    // Tam giác theo cột (thứ tự chỉ số giữ nguyên — z-buffer giữ cái gặp trước khi bằng nhau): cột k chứa tam giác khi
    // lo ≤ x_k ≤ hi.
    let theo_cot = |ds: &[TamX]| -> Vec<Vec<u32>> {
        let mut v = vec![Vec::new(); so];
        for (id, t) in ds.iter().enumerate() {
            let a = ((t.1 - x0) / buoc_x).floor().max(0.0) as usize;
            let b = (((t.2 - x0) / buoc_x).ceil().max(-1.0) + 1.0) as usize;
            for k in a..b.min(so) {
                let x = x0 + k as f32 * buoc_x;
                if t.1 <= x && t.2 >= x {
                    v[k].push(id as u32);
                }
            }
        }
        v
    };
    let (cda, cmat) = (theo_cot(&tda), theo_cot(&tmat));
    // Cột "sạch": nhớ cùng cỡ và mọi tam giác thuộc cột ở vị trí cũ (tập tam giác của cột suy từ vị trí nên cũng trùng).
    let cu = nho.take().filter(|c| c.tda.len() == tda.len() && c.tmat.len() == tmat.len() && c.cot.len() == so);
    let doi_da: Vec<bool> = tda.iter().enumerate().map(|(k, t)| cu.as_ref().is_none_or(|c| c.tda[k] != t.0)).collect();
    let doi_mat: Vec<bool> = tmat.iter().enumerate().map(|(k, t)| cu.as_ref().is_none_or(|c| c.tmat[k] != t.0)).collect();
    // Tam giác dời có thể RỜI cột: so cả danh sách cột cũ (qua vị trí cũ) — đánh dấu cột chứa nó ở vị trí cũ hoặc mới.
    let mut ban = vec![cu.is_none(); so];
    let danh = |ban: &mut [bool], lo: f32, hi: f32| {
        let a = ((lo - x0) / buoc_x).floor().max(0.0) as usize;
        let b = (((hi - x0) / buoc_x).ceil().max(-1.0) + 1.0) as usize;
        (a..b.min(so)).for_each(|k| ban[k] = true);
    };
    if let Some(c) = &cu {
        for (ds, doi, cu_p) in [(&tda, &doi_da, &c.tda), (&tmat, &doi_mat, &c.tmat)] {
            for (k, t) in ds.iter().enumerate().filter(|(k, _)| doi[*k]) {
                danh(&mut ban, t.1, t.2);
                let (lo, hi) = cu_p[k].iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.x), b.max(v.x)));
                danh(&mut ban, lo, hi);
            }
        }
    }
    let d = Do { c: mat.tam, kh: khung(mat), r: mat.r_lon_nhat() * 1.05, tda: &tda, tmat: &tmat, cda: &cda, cmat: &cmat };
    let rong = (f32::MIN, usize::MAX);
    let (mut bd, mut bm) = (vec![rong; SO_MAU], vec![rong; SO_MAU]);
    let mut cot_cu = cu.map(|c| c.cot).unwrap_or_default();
    let cot: Vec<Vec<Khe>> = (0..so)
        .map(|k| {
            if !ban[k] {
                return std::mem::take(&mut cot_cu[k]);
            }
            let mut v = Vec::new();
            d.cot(k, x0 + k as f32 * buoc_x, &mut bd, &mut bm, &mut v);
            v
        })
        .collect();
    let ra = cot.iter().flatten().copied().collect();
    *nho = Some(NhoKhe { tda: tda.iter().map(|t| t.0).collect(), tmat: tmat.iter().map(|t| t.0).collect(), cot });
    ra
}