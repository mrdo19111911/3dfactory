//! Hàm dùng chung cho test so golden `xuong/vang/da/gia_*.npz`.

use glam::DMat4;
use xuong_kieu::kieu::{Mat4, NhanVat};
use xuong_phu::gia::Gia64;
use xuong_vang::kieu::BaoCao;
use xuong_vang::doc::mat4_thanh_hang;
use xuong_vang::kieu::{KetQua, Nguong, Vang};
use xuong_vang::nap::{nap_voi, thu_muc_goc};
use xuong_vang::so::{so_chuoi, so_nguyen, so_so};

/// Ngưỡng: f64 so thẳng Python, và sau khi ép f32.
pub const F64: f64 = 1e-9;
pub const F32: f64 = 1e-6;

/// Nạp golden bắt buộc (thiếu file → panic, không lặng lẽ bỏ qua).
pub fn nap(ca: &str) -> Vang {
    nap_voi(&thu_muc_goc(), "da", ca, true).expect("nạp golden").expect("có golden")
}

fn hang_d(m: &DMat4) -> [f64; 16] {
    m.transpose().to_cols_array()
}

fn hang_f(m: &Mat4) -> [f64; 16] {
    mat4_thanh_hang(m)
}

/// So khung (tên, cha, nghi f64/f32, dai f64/f32, ten_vrm).
pub fn so_khung(bc: &mut BaoCao, v: &Vang, g: &Gia64, nv: &NhanVat) {
    let x = &nv.khung.xuong;
    bc.them(so_chuoi("ra.khung.ten", &g.ten, &v.chuoi("ra.khung.ten").unwrap()));
    let cha: Vec<i64> = g.cha.iter().map(|c| c.map_or(-1, |c| c as i64)).collect();
    bc.them(so_nguyen("ra.khung.cha", &cha, &v.i64("ra.khung.cha").unwrap()));
    let nghi_v = v.f64("ra.khung.nghi").unwrap();
    let nd: Vec<f64> = g.nghi.iter().flat_map(hang_d).collect();
    let nf: Vec<f64> = x.iter().flat_map(|b| hang_f(&b.nghi)).collect();
    bc.them(so_so("ra.khung.nghi f64", &nd, &nghi_v, Nguong::tuyet_doi(F64)));
    bc.them(so_so("ra.khung.nghi f32", &nf, &nghi_v, Nguong::tuyet_doi(F32)));
    let dai_v = v.f64("ra.khung.dai").unwrap();
    let df: Vec<f64> = x.iter().map(|b| b.dai as f64).collect();
    bc.them(so_so("ra.khung.dai f64", &g.dai, &dai_v, Nguong::tuyet_doi(F64)));
    bc.them(so_so("ra.khung.dai f32", &df, &dai_v, Nguong::tuyet_doi(F32)));
    let mut vrm: Vec<(String, i64)> = g.ten_vrm.iter().map(|(t, i)| (t.ten().to_string(), *i as i64)).collect();
    vrm.sort();
    let ten: Vec<&str> = vrm.iter().map(|(t, _)| t.as_str()).collect();
    let xs: Vec<i64> = vrm.iter().map(|(_, i)| *i).collect();
    bc.them(so_chuoi("ra.khung.vrm_ten", &ten, &v.chuoi("ra.khung.vrm_ten").unwrap()));
    bc.them(so_nguyen("ra.khung.vrm_xuong", &xs, &v.i64("ra.khung.vrm_xuong").unwrap()));
}

/// Hàng da (xương, w) bỏ w ≤ 0, xếp theo xương — so như TẬP (thứ tự ô bằng nhau của argsort không cố định).
fn tap(chi: &[i64], w: &[f64], k: usize) -> (Vec<i64>, Vec<f64>, Vec<i64>) {
    let (mut xs, mut ws, mut dem) = (vec![], vec![], vec![]);
    for (c, r) in chi.chunks(k).zip(w.chunks(k)) {
        let mut h: Vec<(i64, f64)> = c.iter().copied().zip(r.iter().copied()).filter(|p| p.1 > 0.0).collect();
        h.sort_by_key(|p| p.0);
        dem.push(h.len() as i64);
        xs.extend(h.iter().map(|p| p.0));
        ws.extend(h.iter().map(|p| p.1));
    }
    (xs, ws, dem)
}

/// So lưới (đỉnh, tam) và da (f64 bảng K, f32 CSR).
pub fn so_luoi(bc: &mut BaoCao, v: &Vang, g: &Gia64, nv: &NhanVat) {
    let dinh_v = v.f64("ra.dinh").unwrap();
    let dd: Vec<f64> = g.dinh.iter().flat_map(|p| p.to_array()).collect();
    let df: Vec<f64> = nv.dinh.iter().flat_map(|p| p.to_array().map(|x| x as f64)).collect();
    bc.them(so_so("ra.dinh f64", &dd, &dinh_v, Nguong::tuyet_doi(F64)));
    bc.them(so_so("ra.dinh f32", &df, &dinh_v, Nguong::tuyet_doi(F32)));
    let tam: Vec<i64> = nv.tam.iter().flat_map(|t| t.map(|i| i as i64)).collect();
    bc.them(so_nguyen("ra.tam", &tam, &v.i64("ra.tam").unwrap()));
    let k = v.hinh("ra.da.chi_so").unwrap()[1];
    let chi_v = v.i64("ra.da.chi_so").unwrap();
    let (xv, wv, nv_dem) = tap(&chi_v, &v.f64("ra.da.w64").unwrap(), k);
    let chi_r: Vec<i64> = g.chi_so.iter().map(|&c| c as i64).collect();
    let (xr, wr, dem_r) = tap(&chi_r, &g.trong_so, g.k);
    bc.them(so_nguyen("ra.da so o/dinh", &dem_r, &nv_dem));
    bc.them(so_nguyen("ra.da xuong", &xr, &xv));
    bc.them(so_so("ra.da.w64", &wr, &wv, Nguong::tuyet_doi(F64)));
    // f32: CSR của NhanVat so với trong_so f32 của Python.
    let (x32, w32, _) = tap(&chi_v, &v.f64("ra.da.trong_so").unwrap(), k);
    let da = nv.da.as_ref().expect("có da");
    let (mut xc, mut wc) = (vec![], vec![]);
    for i in 0..da.so_dinh() {
        let (x, w) = da.hang(i);
        let mut h: Vec<(i64, f64)> = x.iter().map(|&b| b as i64).zip(w.iter().map(|&t| t as f64)).collect();
        h.sort_by_key(|p| p.0);
        xc.extend(h.iter().map(|p| p.0));
        wc.extend(h.iter().map(|p| p.1));
    }
    bc.them(so_nguyen("ra.da csr xuong", &xc, &x32));
    bc.them(so_so("ra.da.trong_so f32", &wc, &w32, Nguong::tuyet_doi(F32)));
}

/// In một dòng tóm tắt lệch lớn nhất (f64 / f32) của ca rồi kiểm.
pub fn ket(bc: BaoCao) {
    let max = |duoi: &str| {
        bc.ket_qua.iter().filter(|k: &&KetQua| k.khoa.ends_with(duoi)).map(|k| k.lech_max).fold(0.0, f64::max)
    };
    println!("LECH_MAX {}: f64 = {:e}, f32 = {:e}", bc.ca, max("f64").max(max("w64")), max("f32"));
    bc.kiem();
}
