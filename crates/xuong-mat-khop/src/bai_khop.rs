//! Bài khớp L3 đã chuẩn bị: tập đỉnh dư (đỉnh nghe xương được chọn ∪ vùng đích), ánh xạ xương → ô ẩn, tính tiến
//! LBS quanh đầu xương ở f64. Chuẩn bị O(nnz(da) + n), tính tiến O(số đỉnh dư × ảnh hưởng).

use crate::kieu::{Hinh, LoiMat, VaoKhop, GIOI_HAN_DELTA, NGUONG_DOI, NGUONG_RO_MM};
use glam::{DQuat, DVec3};

/// Tư thế lệch của các ô (xương được chọn): dời + xoay quanh đầu xương, hệ thế giới.
#[derive(Clone, Debug)]
pub(crate) struct TuThe {
    pub t: Vec<DVec3>,
    pub r: Vec<DQuat>,
}

impl TuThe {
    pub fn don_vi(so_o: usize) -> Self {
        TuThe { t: vec![DVec3::ZERO; so_o], r: vec![DQuat::IDENTITY; so_o] }
    }
}

/// Bài khớp: mỗi đỉnh dư k có vị trí nghỉ `p[k]`, đích tuyệt đối `dich[k]`, các ô `o[a..b]` với trọng số `w[a..b]`
/// (a, b = `con_tro[k], con_tro[k+1]`); `trong_dich[k]` = thuộc vùng đích (tính RMS).
#[derive(Clone, Debug, Default)]
pub(crate) struct Bai {
    pub p: Vec<DVec3>,
    pub dich: Vec<DVec3>,
    pub trong_dich: Vec<bool>,
    /// Hệ số nặng của phần dư từng đỉnh (1 lúc đầu; vòng minimax nâng đỉnh lệch nhiều).
    pub nang: Vec<f64>,
    pub con_tro: Vec<usize>,
    pub o: Vec<usize>,
    pub w: Vec<f64>,
    /// Ô → chỉ số xương; đầu xương của ô.
    pub xuong: Vec<u32>,
    pub dau: Vec<DVec3>,
}

/// Sai số của một nghiệm trên bài (mm). Đỉnh ngoài bài không dời và có đích 0 nên lệch 0, không tính.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SaiSo {
    /// RMS trên vùng đích; max trên mọi đỉnh.
    pub rms: f32,
    pub max: f32,
    /// RMS trên mọi đỉnh bị dời (đích ≠ 0 hoặc dời > `NGUONG_DOI`).
    pub rms_moi: f32,
    /// Dời lớn nhất ngoài vùng đích, số đỉnh ngoài vùng đích dời > `NGUONG_RO_MM`.
    pub ro: f32,
    pub so_ro: usize,
}

/// Kiểm kích thước + giá trị hữu hạn của đầu vào và hình đích; hàng da có xương lặp, delta quá `GIOI_HAN_DELTA`
/// → `Err` (xương lặp làm hệ chuẩn tắc thiếu khối chéo, thành lỗi "không xác định dương" khó hiểu).
pub(crate) fn kiem_vao(vao: &VaoKhop, dich: &Hinh) -> Result<(), LoiMat> {
    let n = vao.nen.len();
    let kt = |vat: &str, can: usize, co: usize| if can == co { Ok(()) } else { Err(LoiMat::KichThuoc { vat: vat.into(), can, co }) };
    kt("hàng da", n, vao.da.so_dinh())?;
    kt("mặt nạ xương được dời", vao.dau.len(), vao.duoc_doi.len())?;
    kt("delta hình đích", dich.chi_so.len(), dich.delta.len())?;
    vao.da.kiem(n, vao.dau.len()).map_err(LoiMat::from)?;
    if let Some(&i) = dich.chi_so.iter().find(|&&i| i as usize >= n) {
        return Err(LoiMat::Khac(format!("hình {}: chỉ số đỉnh {i} ngoài lưới {n} đỉnh", dich.ten)));
    }
    let huu_han = vao.nen.iter().chain(vao.dau).chain(&dich.delta).all(|p| p.is_finite());
    if !huu_han || vao.da.trong_so.iter().any(|w| !w.is_finite()) {
        return Err(LoiMat::Khac(format!("hình {}: có giá trị không hữu hạn trong đầu vào", dich.ten)));
    }
    if let Some(d) = dich.delta.iter().find(|d| d.length() > GIOI_HAN_DELTA) {
        return Err(LoiMat::Khac(format!("hình {}: delta {d} dài quá {GIOI_HAN_DELTA} m", dich.ten)));
    }
    for i in 0..n {
        let xs = vao.da.hang(i).0;
        if let Some((k, x)) = xs.iter().enumerate().find(|(k, x)| xs[..*k].contains(x)) {
            return Err(LoiMat::Khac(format!("hàng da đỉnh {i}: xương {x} lặp (ô {k})")));
        }
    }
    Ok(())
}

/// Delta đích dày (n đỉnh, cộng dồn ô trùng) + mặt nạ vùng đích |delta| ≥ `ty_le` × max|delta|.
pub(crate) fn delta_day(n: usize, dich: &Hinh, ty_le: f32) -> (Vec<DVec3>, Vec<bool>) {
    let mut d = vec![DVec3::ZERO; n];
    for (&i, v) in dich.chi_so.iter().zip(&dich.delta) {
        d[i as usize] += v.as_dvec3();
    }
    let lon = d.iter().map(|v| v.length()).fold(0.0, f64::max);
    let nguong = (lon * ty_le as f64).max(1e-9);
    let ho_tro = d.iter().map(|v| lon > 0.0 && v.length() >= nguong).collect();
    (d, ho_tro)
}

/// Dựng bài từ đầu vào đã kiểm, delta dày `d`, vùng đích `ho_tro` và mặt nạ xương chọn `chon`; đỉnh ngoài vùng
/// đích có nặng ban đầu `nang_ngoai`.
pub(crate) fn dung_bai(vao: &VaoKhop, d: &[DVec3], ho_tro: &[bool], chon: &[bool], nang_ngoai: f64) -> Bai {
    let mut o_cua = vec![usize::MAX; vao.dau.len()];
    let mut bai = Bai { con_tro: vec![0], ..Default::default() };
    for (b, _) in chon.iter().enumerate().filter(|(_, &c)| c) {
        o_cua[b] = bai.xuong.len();
        bai.xuong.push(b as u32);
        bai.dau.push(vao.dau[b].as_dvec3());
    }
    for (i, p) in vao.nen.iter().enumerate() {
        let (xs, ws) = vao.da.hang(i);
        let truoc = bai.o.len();
        for (&x, &w) in xs.iter().zip(ws) {
            let o = o_cua[x as usize];
            if o != usize::MAX && w != 0.0 {
                bai.o.push(o);
                bai.w.push(w as f64);
            }
        }
        if bai.o.len() > truoc || ho_tro[i] || d[i] != DVec3::ZERO {
            let p = p.as_dvec3();
            bai.p.push(p);
            bai.dich.push(p + d[i]);
            bai.trong_dich.push(ho_tro[i]);
            bai.nang.push(if ho_tro[i] { 1.0 } else { nang_ngoai });
            bai.con_tro.push(bai.o.len());
        }
    }
    bai
}

impl Bai {
    pub fn so_dinh(&self) -> usize {
        self.p.len()
    }

    /// Vị trí đỉnh dư `k` sau LBS: p + Σ w (dau + R (p − dau) + t − p).
    pub fn dat(&self, k: usize, tt: &TuThe) -> DVec3 {
        let p = self.p[k];
        let mut q = p;
        for j in self.con_tro[k]..self.con_tro[k + 1] {
            let (o, w) = (self.o[j], self.w[j]);
            q += (self.dau[o] + tt.r[o] * (p - self.dau[o]) + tt.t[o] - p) * w;
        }
        q
    }

    /// Σ nặng × |đạt − đích|² trên mọi đỉnh dư.
    pub fn chi_phi(&self, tt: &TuThe) -> f64 {
        (0..self.so_dinh()).map(|k| self.nang[k] * (self.dat(k, tt) - self.dich[k]).length_squared()).sum()
    }

    /// Lệch |đạt − đích| (m) từng đỉnh dư.
    pub fn lech(&self, tt: &TuThe) -> Vec<f64> {
        (0..self.so_dinh()).map(|k| (self.dat(k, tt) - self.dich[k]).length()).collect()
    }

    /// Sai số (mm) của tư thế `tt` trên mọi đỉnh dư: RMS vùng đích, max, RMS đỉnh bị dời, rò ngoài vùng đích.
    pub fn sai_so(&self, tt: &TuThe) -> SaiSo {
        self.sai_so_loc(tt, false)
    }

    /// Như `sai_so` nhưng chỉ trên đỉnh chỉnh được (nghe ít nhất một ô) — lệch của đỉnh khác không đổi theo nghiệm.
    pub fn sai_so_chinh_duoc(&self, tt: &TuThe) -> SaiSo {
        self.sai_so_loc(tt, true)
    }

    fn sai_so_loc(&self, tt: &TuThe, chi_chinh_duoc: bool) -> SaiSo {
        let (mut dich, mut moi, mut ra) = ((0.0f64, 0usize), (0.0f64, 0usize), SaiSo::default());
        let mut lon = 0.0f64;
        for k in 0..self.so_dinh() {
            if chi_chinh_duoc && self.con_tro[k] == self.con_tro[k + 1] {
                continue;
            }
            let q = self.dat(k, tt);
            let e = (q - self.dich[k]).length() * 1000.0;
            let doi = (q - self.p[k]).length();
            lon = lon.max(e);
            if self.trong_dich[k] {
                dich = (dich.0 + e * e, dich.1 + 1);
            } else {
                ra.ro = ra.ro.max((doi * 1000.0) as f32);
                ra.so_ro += (doi * 1000.0 > NGUONG_RO_MM) as usize;
            }
            if doi > NGUONG_DOI || self.dich[k] != self.p[k] {
                moi = (moi.0 + e * e, moi.1 + 1);
            }
        }
        let rms = |(t, d): (f64, usize)| (t / d.max(1) as f64).sqrt() as f32;
        SaiSo { rms: rms(dich), max: lon as f32, rms_moi: rms(moi), ..ra }
    }
}
