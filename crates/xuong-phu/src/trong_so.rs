//! Trọng số dạng bộ ba (đỉnh, xương, w) và việc chung của lớp xương phụ — chuyển từ `bo_xuong/_phu_da.py`
//! (da_bo_ba, bo_ba_thanh_da, mu, thay_cot, tong_theo_dinh, noi_xuong, mui, xuong_phu_con; SO_MUI), DA-2.2.
//! Mọi phép tính ở f64 (như numpy); chỉ ép f32 khi về `Da` / `Mat4`.

use glam::{DMat3, DVec3};
use xuong_kieu::kieu::{BoKhung, Da, LopXuong, Mat4, Vec3, Xuong};

use crate::kieu::{BoBa, LoiPhu, Mui};

/// Số xương sửa (múi) quanh một khớp (`SO_MUI` của Python).
pub const SO_MUI: usize = 4;

/// Các ô trọng số > 0 của `da` (như `da_bo_ba`), theo đỉnh rồi theo thứ tự trong hàng.
pub fn da_bo_ba(da: &Da) -> BoBa {
    let mut bb = BoBa::default();
    for i in 0..da.so_dinh() {
        let (x, w) = da.hang(i);
        for (&c, &t) in x.iter().zip(w) {
            if t > 0.0 {
                bb.hang.push(i as u32);
                bb.cot.push(c);
                bb.gt.push(t as f64);
            }
        }
    }
    bb
}

/// Bộ ba → `Da` CSR (hàng giảm dần, Σw = 1); `k_toi_da` = trần số xương/đỉnh (None = không cắt).
/// Như Python: bỏ ô ≤ 1e-9, xếp ổn định theo (đỉnh, −w), cắt k, chia tổng ở f64 rồi ép f32.
pub fn bo_ba_thanh_da(bb: &BoBa, so_dinh: usize, k_toi_da: Option<usize>) -> Da {
    let mut hang: Vec<Vec<(u32, f64)>> = vec![Vec::new(); so_dinh];
    for ((&h, &c), &g) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        if g > 1e-9 {
            hang[h as usize].push((c, g));
        }
    }
    let mut da = Da { con_tro: Vec::with_capacity(so_dinh + 1), xuong: Vec::new(), trong_so: Vec::new() };
    da.con_tro.push(0);
    for h in &mut hang {
        // sort_by ổn định = lexsort((−gt, hang)) của numpy.
        h.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        if let Some(k) = k_toi_da {
            h.truncate(k);
        }
        let tong: f64 = h.iter().map(|p| p.1).sum();
        let chia = if tong > 0.0 { tong } else { 1.0 };
        for &(c, g) in h.iter() {
            let w = (g / chia) as f32;
            if w != 0.0 {
                da.xuong.push(c);
                da.trong_so.push(w);
            }
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Hàm mũ tam giác trên `so_nut` nút cách đều trong [0, 1] (t ngoài khoảng bị kẹp): n × so_nut, phẳng theo hàng.
/// Tổng mỗi hàng = 1; nút thứ j xoay θ·j/(n−1) thì đỉnh ở toạ độ t xoay đúng θ·t.
pub fn mu(t: &[f64], so_nut: usize) -> Vec<f64> {
    let mut ra = Vec::with_capacity(t.len() * so_nut);
    let buoc = so_nut.saturating_sub(1) as f64;
    for &x in t {
        let u = x.clamp(0.0, 1.0) * buoc;
        ra.extend((0..so_nut).map(|j| (1.0 - (u - j as f64).abs()).clamp(0.0, 1.0)));
    }
    ra
}

/// Mỗi ô (v, cot_cu, w) thành các ô (v, cot_moi[j], w · he_so[v·len(cot_moi) + j]).
/// Thứ tự như Python: các ô giữ nguyên trước, các ô mới sau.
pub fn thay_cot(bb: &BoBa, cot_cu: u32, cot_moi: &[u32], he_so_theo_dinh: &[f64]) -> BoBa {
    let m = cot_moi.len();
    let mut ra = BoBa::default();
    let mut doi = Vec::new();
    for (i, &c) in bb.cot.iter().enumerate() {
        if c == cot_cu {
            doi.push(i);
        } else {
            ra.hang.push(bb.hang[i]);
            ra.cot.push(c);
            ra.gt.push(bb.gt[i]);
        }
    }
    for i in doi {
        let v = bb.hang[i];
        for (j, &c) in cot_moi.iter().enumerate() {
            ra.hang.push(v);
            ra.cot.push(c);
            ra.gt.push(bb.gt[i] * he_so_theo_dinh[v as usize * m + j]);
        }
    }
    ra
}

/// Tổng trọng số mỗi đỉnh trên nhóm cột `cac_cot` (N,).
pub fn tong_theo_dinh(bb: &BoBa, cac_cot: &[u32], so_dinh: usize) -> Vec<f64> {
    let mut ra = vec![0.0; so_dinh];
    for ((&h, c), &g) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        if cac_cot.contains(c) {
            ra[h as usize] += g;
        }
    }
    ra
}

/// Khung mới = khung cũ + các xương mới ở CUỐI (lớp `lop`), giữ ten_vrm (và `nghich_gan` nếu có — xương mới
/// dùng nghịch đảo nghỉ). Độ dài `ten`, `cha`, `nghi`, `dai` phải bằng nhau.
pub fn noi_xuong(khung: &BoKhung, ten: &[String], cha: &[usize], nghi: &[Mat4], dai: &[f32], lop: LopXuong)
                 -> Result<BoKhung, LoiPhu> {
    let n = ten.len();
    if cha.len() != n || nghi.len() != n || dai.len() != n {
        return Err(LoiPhu::Khac(format!("noi_xuong: {n} tên nhưng {} cha, {} nghỉ, {} dài", cha.len(), nghi.len(),
                                        dai.len())));
    }
    let mut xuong = khung.xuong.clone();
    for i in 0..n {
        xuong.push(Xuong { ten: ten[i].clone(), cha: Some(cha[i]), nghi: nghi[i], dai: dai[i], lop });
    }
    let mut ra = BoKhung::moi(xuong, khung.ten_vrm.clone())?;
    if let Some(ng) = &khung.nghich_gan {
        let mut ng = ng.clone();
        ng.extend(nghi.iter().map(|m| m.as_dmat4().inverse().as_mat4()));
        ra.dat_nghich_gan(Some(ng))?;
    }
    Ok(ra)
}

/// 4 múi quanh trục xương `i_duoi` (±X, ±Z của nó): ma trận nghỉ (gốc ở đầu xương, Y chĩa ra ngoài, Z dọc trục),
/// trọng số múi theo đỉnh theo cos² góc lệch quanh trục (tổng = 1), khoảng cách đỉnh–trục.
pub fn mui(khung: &BoKhung, dinh: &[Vec3], i_duoi: usize) -> Mui {
    let m = khung.xuong[i_duoi].nghi.as_dmat4();
    let r = DMat3::from_mat4(m);
    let goc = m.w_axis.truncate();
    let truc = r.y_axis;
    let huong = [r.x_axis, r.z_axis, -r.x_axis, -r.z_axis];
    let mut w = Vec::with_capacity(dinh.len());
    let mut bk = Vec::with_capacity(dinh.len());
    for p in dinh {
        let p = p.as_dvec3() - goc;
        let p = p - truc * p.dot(truc);
        let d = p.length();
        let mut h = [1.0 / SO_MUI as f64; 4];
        if d > 1e-9 {
            let u = p / d;
            for k in 0..SO_MUI {
                h[k] = u.dot(huong[k]).max(0.0).powi(2);
            }
            let s: f64 = h.iter().sum();
            h.iter_mut().for_each(|x| *x /= s);
        }
        w.push(h);
        bk.push(d);
    }
    let nghi = huong.iter().map(|&hk| ma_tran_cot(hk.cross(truc), hk, truc, goc)).collect();
    Mui { nghi, w, r: bk }
}

/// Ma trận 4×4 f32 từ 3 cột trục + gốc (f64).
fn ma_tran_cot(x: DVec3, y: DVec3, z: DVec3, w: DVec3) -> Mat4 {
    glam::DMat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), w.extend(1.0)).as_mat4()
}

/// Chỉ số các xương lớp `lop` là con TRỰC TIẾP của xương `i`.
pub fn xuong_phu_con(khung: &BoKhung, i: usize, lop: LopXuong) -> Vec<usize> {
    khung.xuong.iter().enumerate().filter(|(_, x)| x.cha == Some(i) && x.lop == lop).map(|(j, _)| j).collect()
}
