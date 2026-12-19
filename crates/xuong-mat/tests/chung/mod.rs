//! Nạp đáp án `xuong/vang/mat/vang_mat.npz` (MAT-0.3) thành kiểu của `xuong_mat::kieu`, đã đổi trục sang glTF.
//! Golden ở hệ Python (`_truc = "py"`: z lên, mặt −y, mét); quy tắc đổi = `vang_py/chung.doi_truc_diem`:
//! (x, y, z) → (x, z, −y) cho điểm, delta, tâm, trục-góc, tịnh tiến (chỉ đổi chỗ + đổi dấu: chính xác từng bit).

use xuong_kieu::kieu::{DVec3, KhopDinh, Vec3};
use xuong_mat::kieu::{Hinh, KhopRigify, NhomTrongSo};
use xuong_vang::kieu::Vang;

/// Dữ liệu đáp án đã đổi trục. `luoi[k]` = lưới tuyệt đối thứ k = (d·37 + n)·2 + g.
pub struct DapAn {
    pub ten_arkit: Vec<String>,
    pub ten_lai: Vec<String>,
    pub gia_tri: Vec<f64>,
    pub dang: Vec<String>,
    pub l3: Vec<Hinh>,
    pub nhom: NhomTrongSo,
    pub khop: KhopRigify,
    pub nen: Vec<Vec<DVec3>>,
    pub luoi: Vec<Vec<DVec3>>,
    /// ra.tam (dáng × núm), ra.truc_goc / ra.tinh_tien (giá trị × núm), đã đổi trục.
    pub tam: Vec<DVec3>,
    pub truc_goc: Vec<DVec3>,
    pub tinh_tien: Vec<DVec3>,
    pub vang: Vang,
}

pub fn doi_truc(p: [f64; 3]) -> DVec3 {
    DVec3::new(p[0], p[2], -p[1])
}

fn diem(v: &[f64]) -> Vec<DVec3> {
    v.chunks_exact(3).map(|c| doi_truc([c[0], c[1], c[2]])).collect()
}

fn con_tro(v: &Vang, k: &str) -> Vec<usize> {
    v.i64(k).unwrap().iter().map(|&x| x as usize).collect()
}

fn chi_so(v: &Vang, k: &str) -> Vec<u32> {
    v.i64(k).unwrap().iter().map(|&x| x as u32).collect()
}

fn nap_l3(v: &Vang) -> Vec<Hinh> {
    let (ten, ct, cs, dl) = (v.chuoi("vao.l3.ten").unwrap(), con_tro(v, "vao.l3.con_tro"), chi_so(v, "vao.l3.chi_so"), v.f32("vao.l3.delta").unwrap());
    let dl: Vec<Vec3> = dl.chunks_exact(3).map(|c| Vec3::new(c[0], c[2], -c[1])).collect();
    ten.iter()
        .enumerate()
        .map(|(i, t)| Hinh { ten: t.clone(), chi_so: cs[ct[i]..ct[i + 1]].to_vec(), delta: dl[ct[i]..ct[i + 1]].to_vec() })
        .collect()
}

fn nap_nhom(v: &Vang) -> NhomTrongSo {
    let (ten, ct, cs, w) = (v.chuoi("vao.nhom.ten").unwrap(), con_tro(v, "vao.nhom.con_tro"), chi_so(v, "vao.nhom.chi_so"), v.f32("vao.nhom.trong_so").unwrap());
    let mut g = NhomTrongSo::rong();
    for (i, t) in ten.iter().enumerate() {
        g.them(t, &cs[ct[i]..ct[i + 1]], &w[ct[i]..ct[i + 1]]);
    }
    g
}

/// Khớp: trọng số f64 → f32 (kiểu lõi), giữ nguyên chưa chuẩn hoá; `ap::vi_tri_khop` chia Σ w như Python.
fn nap_khop(v: &Vang) -> KhopRigify {
    let (ten, ct, cs, w) = (v.chuoi("vao.khop.ten").unwrap(), con_tro(v, "vao.khop.con_tro"), chi_so(v, "vao.khop.chi_so"), v.f64("vao.khop.trong_so").unwrap());
    let mut k = KhopRigify::default();
    for (i, t) in ten.iter().enumerate() {
        let trong_so = w[ct[i]..ct[i + 1]].iter().map(|&x| x as f32).collect();
        k.them(t, KhopDinh { chi_so: cs[ct[i]..ct[i + 1]].to_vec(), trong_so, lech: Vec3::ZERO });
    }
    k
}

/// Khôi phục 370 lưới tuyệt đối từ dạng thưa (`ra.con_tro`, `ra.chi_so`, `ra.dinh`).
fn khoi_phuc(v: &Vang, nen: &[Vec<DVec3>], moi_dang: usize) -> Vec<Vec<DVec3>> {
    let (ct, cs, dinh) = (con_tro(v, "ra.con_tro"), chi_so(v, "ra.chi_so"), diem(&v.f64("ra.dinh").unwrap()));
    (0..ct.len() - 1)
        .map(|k| {
            let mut y = nen[k / moi_dang].clone();
            for j in ct[k]..ct[k + 1] {
                y[cs[j] as usize] = dinh[j];
            }
            y
        })
        .collect()
}

/// Nạp đáp án; thiếu file → None (xuong-vang in dòng "BỎ QUA").
pub fn nap() -> Option<DapAn> {
    let v = xuong_vang::nap::nap("mat", "vang_mat").expect("đọc vang_mat.npz")?;
    assert_eq!(v.truc(), "py", "golden MAT-0.3 lưu ở hệ Python");
    let dang = v.chuoi("vao.dang.ten").unwrap();
    let nen_phang = diem(&v.f64("vao.nen").unwrap());
    let so_dinh = nen_phang.len() / dang.len();
    let nen: Vec<Vec<DVec3>> = nen_phang.chunks_exact(so_dinh).map(|c| c.to_vec()).collect();
    let (ten_lai, gia_tri) = (v.chuoi("vao.ten_lai").unwrap(), v.f64("vao.gia_tri").unwrap());
    let luoi = khoi_phuc(&v, &nen, ten_lai.len() * gia_tri.len());
    Some(DapAn {
        ten_arkit: v.chuoi("vao.ten_arkit").unwrap(),
        l3: nap_l3(&v),
        nhom: nap_nhom(&v),
        khop: nap_khop(&v),
        tam: diem(&v.f64("ra.tam").unwrap()),
        truc_goc: diem(&v.f64("ra.truc_goc").unwrap()),
        tinh_tien: diem(&v.f64("ra.tinh_tien").unwrap()),
        ten_lai,
        gia_tri,
        dang,
        nen,
        luoi,
        vang: v,
    })
}
