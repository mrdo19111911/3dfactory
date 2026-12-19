use super::*;
use crate::gia::{dau_gia, DauGia};
use crate::kieu::{BoXuongPhim, Da, Ke};
use crate::mat_na::y_moi_duoi;

/// Đầu giả: rigify = jaw (ham), eye.L, eye.R; lớp mới = 8 xương môi. Da thân 3 xương: spine, neck, head —
/// head = clamp((y − 1,52)/0,06), neck = phần còn lại (cổ phủ tới tận khe miệng, như lỗi B1).
struct Ca {
    g: DauGia,
    bo: BoXuongPhim,
    ke: Ke,
    da_than: Da,
    ten: Vec<String>,
    /// Mảnh lưới: 0 = đầu (da), 1 = mắt trái, 2 = mắt phải (theo `khoang`).
    manh: Vec<u32>,
}

fn ca() -> Ca {
    let g = dau_gia();
    let mut xuong = vec![g.xuong[1].clone(), g.xuong[2].clone(), g.xuong[3].clone()];
    for (x, t) in xuong.iter_mut().zip(["jaw", "eye.L", "eye.R"]) {
        x.ten = t.into();
    }
    xuong.extend(g.xuong[4..].iter().cloned());
    let bo = BoXuongPhim { xuong, so_rigify: 3, tren_duong: vec![] };
    let n_da = g.khoang[0].end as usize;
    let tam: Vec<[u32; 3]> = g.nv.tam.iter().copied().filter(|t| t.iter().all(|&i| (i as usize) < n_da)).collect();
    let ke = Ke::tu_tam(&tam, g.nv.dinh.len());
    let mut da_than = Da { con_tro: vec![0], ..Default::default() };
    for p in &g.nv.dinh {
        let h = ((p.y - 1.52) / 0.06).clamp(0.0, 1.0);
        for (b, w) in [(2u32, h), (1, 1.0 - h)].into_iter().filter(|x| x.1 > 0.0) {
            da_than.xuong.push(b);
            da_than.trong_so.push(w);
        }
        da_than.con_tro.push(da_than.xuong.len() as u32);
    }
    let manh = (0..g.nv.dinh.len() as u32).map(|i| g.khoang.iter().position(|k| k.contains(&i)).unwrap_or(0) as u32).collect();
    Ca { g, bo, ke, da_than, ten: ["spine", "neck", "head"].map(String::from).to_vec(), manh }
}

fn vao(c: &Ca) -> VaoTrongSo<'_> {
    let y = y_moi_duoi(&c.bo, &c.g.nv.dinh).unwrap();
    VaoTrongSo { dinh: &c.g.nv.dinh, ke_da: &c.ke, bo: &c.bo, nhom: &c.g.nhom, da_than: &c.da_than, ten_than: &c.ten, y_moi_duoi: y, manh: &c.manh }
}

/// Mảnh răng cứng: đổi tên xương mắt trái thành `teeth.T` → mọi đỉnh mảnh mắt trái chỉ nghe xương đó, trọng số 1;
/// mảnh mắt phải (xương `eye.R`) và da giữ nguyên.
#[test]
fn manh_rang_cung() {
    let mut c = ca();
    let r0 = dung_trong_so(&vao(&c), &ThamSoTrongSo::default()).unwrap();
    assert_eq!(r0.bao.so_dinh_cung, 0);
    c.bo.xuong[1].ten = "teeth.T".into();
    c.g.nhom.ten.iter_mut().filter(|t| *t == "DEF-eye.L").for_each(|t| *t = "DEF-teeth.T".into());
    let r = dung_trong_so(&vao(&c), &ThamSoTrongSo::default()).unwrap();
    assert_eq!(r.bao.so_dinh_cung, c.g.khoang[1].len());
    for i in 0..c.g.nv.dinh.len() as u32 {
        let h = r.da.hang(i as usize);
        if c.g.khoang[1].contains(&i) {
            assert_eq!((h.0, h.1), (&[3 + 1][..], &[1.0f32][..]), "đỉnh răng {i}");
        } else {
            assert_eq!(h, r0.da.hang(i as usize), "đỉnh ngoài mảnh răng {i} đổi");
        }
    }
    let ngan = vec![0u32; 3];
    assert!(dung_trong_so(&VaoTrongSo { manh: &ngan, ..vao(&c) }, &ThamSoTrongSo::default()).is_err());
}

fn w_cua(da: &Da, i: usize, b: u32) -> f32 {
    let (x, w) = da.hang(i);
    x.iter().zip(w).filter(|(&k, _)| k == b).map(|(_, &v)| v).sum()
}

#[test]
fn luat_b1_va_tong() {
    let c = ca();
    let v = vao(&c);
    let ts = ThamSoTrongSo::default();
    let r = dung_trong_so(&v, &ts).unwrap();
    let (n, so) = (c.g.nv.dinh.len(), 3 + c.bo.xuong.len());
    r.da.kiem(n, so).unwrap();
    r.truoc_cat.kiem(n, so).unwrap();
    let y_tren = v.y_moi_duoi - 0.015;
    assert!((r.bao.y_tren - y_tren).abs() < 1e-7);
    let (mut co_mat, mut dai) = (0, 0);
    for (i, p) in c.g.nv.dinh.iter().enumerate() {
        let (x, w) = r.da.hang(i);
        assert!(x.len() <= 8);
        assert!((w.iter().map(|&a| a as f64).sum::<f64>() - 1.0).abs() < 1e-5);
        let co = w_cua(&r.da, i, 1);
        let co_goc = w_cua(&c.da_than, i, 1);
        if p.y >= y_tren {
            // Trong mặt nạ: chỉ head + xương mặt.
            assert!(x.iter().all(|&b| b == 2 || b >= 3), "đỉnh {i} y {} có xương thân {x:?}", p.y);
            co_mat += x.iter().any(|&b| b >= 3) as usize;
        } else if p.y <= y_tren - 0.02 {
            assert!((co - co_goc).abs() < 1e-6, "dưới dải: cổ giữ nguyên");
        } else {
            assert!(co <= co_goc + 1e-6);
            dai += (co > 0.0 && co < co_goc) as usize;
        }
        // Phần mặt (xương ≥ 3) + head = head gốc + phần cổ đã dồn.
        let mat_dau: f32 = x.iter().zip(w).filter(|(&b, _)| b == 2 || b >= 3).map(|(_, &a)| a).sum();
        assert!((mat_dau - (1.0 - co)).abs() < 1e-5);
    }
    assert!(co_mat > 100 && dai > 10, "{co_mat} {dai}");
    // Xa môi (phủ = 0) trong nhóm jaw: trọng số jaw = min(1, head gốc).
    let (jaw, _) = c.g.nhom.nhom("DEF-jaw").unwrap();
    let mut thu = 0;
    for &i in jaw {
        let i = i as usize;
        if r.truoc_cat.hang(i).0.iter().all(|&b| b < 3 + 3) {
            let can = w_cua(&c.da_than, i, 2).min(1.0);
            assert!((w_cua(&r.truoc_cat, i, 3) - can).abs() < 1e-5, "đỉnh {i}");
            thu += 1;
        }
    }
    assert!(thu > 50, "{thu}");
}

#[test]
fn cat_k_nho_bao_dung() {
    let c = ca();
    let ts = ThamSoTrongSo { k: 2, ..Default::default() };
    let r = dung_trong_so(&vao(&c), &ts).unwrap();
    let (mut lon, mut tong, mut so) = (0.0f64, 0.0f64, 0usize);
    for i in 0..r.truoc_cat.so_dinh() {
        let mut w: Vec<f64> = r.truoc_cat.hang(i).1.iter().map(|&a| a as f64).collect();
        if w.is_empty() {
            continue;
        }
        w.sort_by(|a, b| b.total_cmp(a));
        let m = w[2.min(w.len())..].iter().sum::<f64>() / w.iter().sum::<f64>();
        (lon, tong, so) = (lon.max(m), tong + m, so + 1);
        assert!(r.da.hang(i).0.len() <= 2);
    }
    assert!(lon > 0.0);
    assert!((r.bao.cat.mat_lon_nhat as f64 - lon).abs() < 1e-5);
    assert!((r.bao.cat.mat_trung_binh as f64 - tong / so as f64).abs() < 1e-5);
    assert!(r.bao.so_dinh_qua_k > 0);
}

/// Phần bị bỏ khi giữ 8 ô nặng nhất.
fn duoi8(w: &[f32]) -> f32 {
    let mut v = w.to_vec();
    v.sort_by(|a, b| b.total_cmp(a));
    v.iter().skip(8).sum::<f32>() / v.iter().sum::<f32>()
}

#[test]
fn bu_phan_tan() {
    // 12 xương rigify giả (đầu không nằm trên da) cùng phủ đều vùng quanh miệng: rigify mất 4/12 khi cắt 8.
    let mut c = ca();
    let y_mieng = xuong_mat::gia::TAM_DAU.y - 0.036;
    let vung: Vec<u32> = (0..c.g.khoang[0].end).filter(|&i| (c.g.nv.dinh[i as usize].y - y_mieng).abs() < 0.012 && c.g.nv.dinh[i as usize].z > 0.05).collect();
    // Đỉnh trong nhóm `jaw` (vùng môi–hàm) không được bù: tách ra kiểm riêng.
    let ham: Vec<u32> = c.g.nhom.nhom("DEF-jaw").unwrap().0.to_vec();
    let (vung_ham, vung): (Vec<u32>, Vec<u32>) = vung.into_iter().partition(|i| ham.binary_search(i).is_ok());
    for k in 0..12 {
        let mut x = c.bo.xuong[0].clone();
        x.ten = format!("cheek.L.{k:03}");
        x.cha = crate::kieu::KHONG_CHA; // xương má giả đi theo đầu (không thuộc cây hàm)
        c.bo.xuong.insert(3 + k, x);
        c.g.nhom.them(&format!("DEF-cheek.L.{k:03}"), &vung, &vec![1.0; vung.len()]);
    }
    c.bo.so_rigify = 15;
    let lop0 = 3 + 15;
    let r = dung_trong_so(&vao(&c), &ThamSoTrongSo::default()).unwrap();
    let (mut co_gauss, mut khong) = (0, 0);
    for &i in &vung {
        let (x, w) = r.truoc_cat.hang(i as usize);
        if x.iter().any(|&b| b >= lop0) {
            assert!(duoi8(w) <= 0.1 + 1e-4, "đỉnh {i}: {}", duoi8(w));
            co_gauss += 1;
        } else {
            // Không có Gauss để bù: giữ nguyên rigify (đủ 12 xương, bằng nhau; không cắt ngầm trước).
            let ma: Vec<f32> = x.iter().zip(w).filter(|(&b, _)| (6..18).contains(&b)).map(|(_, &a)| a).collect();
            assert!(ma.len() == 12 && ma.iter().all(|&a| (a - ma[0]).abs() < 1e-6), "đỉnh {i}");
            khong += 1;
        }
    }
    assert!(co_gauss > 20 && r.bao.so_dinh_bu > 20, "{co_gauss} {khong} {}", r.bao.so_dinh_bu);
    let r1 = dung_trong_so(&vao(&c), &ThamSoTrongSo { mat_muc_tieu: 1.0, ..Default::default() }).unwrap();
    assert_eq!(r1.bao.so_dinh_bu, 0);
    // Vùng môi–hàm: hàng giữ nguyên như khi không bù (dù rigify phân tán 13 xương).
    assert!(vung_ham.len() > 5, "{}", vung_ham.len());
    for &i in &vung_ham {
        assert_eq!(r.truoc_cat.hang(i as usize), r1.truoc_cat.hang(i as usize), "đỉnh hàm {i} bị bù");
    }
    assert!(r1.bao.cat.mat_lon_nhat > r.bao.cat.mat_lon_nhat);
}

#[test]
fn dau_vao_xau() {
    let c = ca();
    let ts = ThamSoTrongSo::default();
    let mut ten = c.ten.clone();
    ten[2] = "dau".into();
    assert!(dung_trong_so(&VaoTrongSo { ten_than: &ten, ..vao(&c) }, &ts).is_err());
    let ngan = Da { con_tro: vec![0], ..Default::default() };
    assert!(dung_trong_so(&VaoTrongSo { da_than: &ngan, ..vao(&c) }, &ts).is_err());
    assert!(dung_trong_so(&VaoTrongSo { y_moi_duoi: f32::NAN, ..vao(&c) }, &ts).is_err());
    assert!(dung_trong_so(&vao(&c), &ThamSoTrongSo { sigma: 0.0, ..ts }).is_err());
    assert!(dung_trong_so(&vao(&c), &ThamSoTrongSo { ty_le_lop: 1.5, ..ts }).is_err());
}
