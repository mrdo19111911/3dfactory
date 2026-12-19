//! KIỂM ĐỘC LẬP DA-2.1 (agent kiểm, không phải tác giả): mã so riêng, đọc npz thẳng bằng `xuong-npz`.
//! In `KIEM ...` lệch lớn nhất từng mảng; chạy: `cargo test -p xuong-phu --test kiem_da_2_1 -- --nocapture`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use glam::{DMat4, Vec3};
use xuong_kieu::kieu::NhanVat;
use xuong_npz::npz::Npz;
use xuong_phu::gia::{self, Gia64, ThamSoOng};
use xuong_phu::kieu::{GhiPhu, KHOA_GHI_CHU};

fn mo(ca: &str) -> Npz {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vang/da").join(format!("{ca}.npz"));
    Npz::mo(&p).unwrap_or_else(|e| panic!("thiếu golden {}: {e}", p.display()))
}

fn f(z: &mut Npz, k: &str) -> Vec<f64> {
    z.doc(k).unwrap().f64().unwrap()
}

fn lech(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "khác độ dài");
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// Ma trận → 16 số theo HÀNG (như numpy C-order của (B,4,4)).
fn hang(m: &DMat4) -> Vec<f64> {
    m.transpose().to_cols_array().to_vec()
}

/// Da dạng map (đỉnh → {xương: w}), bỏ w ≤ 0.
fn tap(chi: &[i64], w: &[f64], k: usize) -> Vec<BTreeMap<i64, f64>> {
    chi.chunks(k).zip(w.chunks(k)).map(|(c, r)| c.iter().zip(r).filter(|p| *p.1 > 0.0).map(|(a, b)| (*a, *b)).collect())
        .collect()
}

fn lech_da(a: &[BTreeMap<i64, f64>], b: &[BTreeMap<i64, f64>]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut m = 0.0f64;
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "tập xương khác");
        m = x.iter().fold(m, |m, (k, v)| m.max((v - y[k]).abs()));
    }
    m
}

/// So một ca có lưới; trả lệch lớn nhất (f64, f32).
fn so_ca(ca: &str, g: &Gia64) -> (f64, f64) {
    let mut z = mo(ca);
    assert_eq!(z.doc("_truc").unwrap().mot_chuoi().unwrap(), "gltf");
    let nv = g.thanh_nhan_vat();
    let dv = f(&mut z, "ra.dinh");
    let d64 = lech(&g.dinh.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>(), &dv);
    let d32 = lech(&nv.dinh.iter().flat_map(|p| p.to_array().map(f64::from)).collect::<Vec<_>>(), &dv);
    let tam: Vec<i64> = nv.tam.iter().flatten().map(|&i| i as i64).collect();
    assert_eq!(tam, z.doc("ra.tam").unwrap().i64().unwrap(), "{ca}: tam");
    let nghi = f(&mut z, "ra.khung.nghi");
    let n64 = lech(&g.nghi.iter().flat_map(hang).collect::<Vec<_>>(), &nghi);
    let n32 = lech(&nv.khung.xuong.iter().flat_map(|x| hang(&x.nghi.as_dmat4())).collect::<Vec<_>>(), &nghi);
    let cha: Vec<i64> = nv.khung.xuong.iter().map(|x| x.cha.map_or(-1, |c| c as i64)).collect();
    assert_eq!(cha, z.doc("ra.khung.cha").unwrap().i64().unwrap(), "{ca}: cha");
    let ten: Vec<String> = nv.khung.xuong.iter().map(|x| x.ten.clone()).collect();
    assert_eq!(ten.as_slice(), z.doc("ra.khung.ten").unwrap().chuoi().unwrap(), "{ca}: tên");
    let chi = z.doc("ra.da.chi_so").unwrap();
    let k = chi.hinh[1];
    let chi = chi.i64().unwrap();
    let w64 = lech_da(&tap(&g.chi_so.iter().map(|&c| c as i64).collect::<Vec<_>>(), &g.trong_so, g.k),
                      &tap(&chi, &f(&mut z, "ra.da.w64"), k));
    let da = nv.da.as_ref().unwrap();
    let csr: Vec<BTreeMap<i64, f64>> = (0..da.so_dinh())
        .map(|i| { let (x, w) = da.hang(i); x.iter().zip(w).map(|(&a, &b)| (a as i64, b as f64)).collect() })
        .collect();
    let w32 = lech_da(&csr, &tap(&chi, &f(&mut z, "ra.da.trong_so"), k));
    println!("KIEM {ca}: dinh64={d64:e} dinh32={d32:e} nghi64={n64:e} nghi32={n32:e} w64={w64:e} w32={w32:e}");
    (d64.max(n64).max(w64), d32.max(n32).max(w32))
}

fn bat_bien(nv: &NhanVat) {
    for (i, x) in nv.khung.xuong.iter().enumerate() {
        assert!(x.cha.is_none_or(|c| c < i), "{}: cha ≥ con ở {i}", nv.ten);
    }
    let da = nv.da.as_ref().unwrap();
    let s = (0..da.so_dinh()).map(|i| (da.hang(i).1.iter().sum::<f32>() - 1.0).abs()).fold(0.0f32, f32::max);
    println!("KIEM {}: |Σw−1| max = {s:e}", nv.ten);
    assert!(s <= 1e-6);
}

/// Tỉ lệ tam giác có pháp tuyến hướng RA khỏi trục ống (trục: điểm `goc`, hướng `huong`).
fn ti_le_ra_ngoai(nv: &NhanVat, goc: Vec3, huong: Vec3) -> f64 {
    let ra = nv.tam.iter().filter(|t| {
        let [a, b, c] = t.map(|i| nv.dinh[i as usize]);
        let tt = (a + b + c) / 3.0;
        let ban_kinh = (tt - goc) - huong * (tt - goc).dot(huong);
        (b - a).cross(c - a).dot(ban_kinh) > 0.0
    });
    ra.count() as f64 / nv.tam.len() as f64
}

#[test]
fn kiem_trung_golden_va_truc() {
    let mut m = (0.0f64, 0.0f64);
    for (ca, g) in [("gia_ong", gia::ong_thu_f64(&ThamSoOng::default())), ("gia_vai", gia::vai_gia_f64()),
                    ("gia_hang", gia::hang_gia_f64())] {
        let (a, b) = so_ca(ca, &g);
        m = (m.0.max(a), m.1.max(b));
        bat_bien(&g.thanh_nhan_vat());
    }
    println!("KIEM TONG: f64 max = {:e}, f32 max = {:e}", m.0, m.1);
    assert!(m.0 <= 1e-9 && m.1 <= 1e-6);
    // Hướng trục glTF: Python −z → glTF −y (chân), Python +x → glTF +x (tay).
    let (ong, vai, hang) = (gia::ong_thu(), gia::vai_gia(), gia::hang_gia());
    let y = |nv: &NhanVat, t: &str| nv.khung.xuong[nv.khung.vi_tri(t).unwrap()].nghi.y_axis.truncate();
    assert!(y(&ong, "dui").abs_diff_eq(Vec3::NEG_Y, 1e-6) && y(&hang, "dui").abs_diff_eq(Vec3::NEG_Y, 1e-6));
    assert!(y(&hang, "hong").abs_diff_eq(Vec3::Y, 1e-6), "hông chĩa lên");
    assert!(y(&vai, "canh_tay").abs_diff_eq(Vec3::X, 1e-6));
    let r_ong = ti_le_ra_ngoai(&ong, Vec3::new(0.1, 0.0, 0.0), Vec3::Y);
    let r_vai = ti_le_ra_ngoai(&vai, Vec3::new(0.0, 1.3, 0.0), Vec3::X);
    let r_hang = ti_le_ra_ngoai(&hang, Vec3::new(0.1, 0.0, 0.0), Vec3::Y);
    println!("KIEM tam giac ra ngoai: ong={r_ong} vai={r_vai} hang={r_hang}");
}

#[test]
fn kiem_ban_tay() {
    let g = gia::ban_tay_gia_f64(true);
    let mut z = mo("gia_tay");
    let n64 = lech(&g.nghi.iter().flat_map(hang).collect::<Vec<_>>(), &f(&mut z, "ra.khung.nghi"));
    println!("KIEM gia_tay: nghi64={n64:e}");
    assert!(n64 <= 1e-9);
    let nv = g.thanh_nhan_vat();
    bat_bien(&nv);
    let ngon = ["Thumb", "Index", "Middle", "Ring", "Little"];
    for ben in ["left", "right"] {
        let dem = nv.khung.ten_vrm.iter().filter(|(t, _)| t.ten().starts_with(ben) && ngon.iter().any(|n| t.ten().contains(n)));
        assert_eq!(dem.count(), 15, "{ben}");
    }
    // Gương: xương phải = xương trái lật x (đầu, đuôi); đỉnh tay phải = đỉnh tay trái lật x (so như tập gần nhất).
    let b = nv.khung.so_xuong() / 2;
    let lat = |p: Vec3| Vec3::new(-p.x, p.y, p.z);
    let mut lx = 0.0f32;
    for i in 0..b {
        lx = lx.max((nv.khung.dau(i + b) - lat(nv.khung.dau(i))).abs().max_element());
        lx = lx.max((nv.khung.duoi(i + b) - lat(nv.khung.duoi(i))).abs().max_element());
    }
    let n = nv.dinh.len() / 2;
    let da = nv.da.as_ref().unwrap();
    let (mut ld, mut lw) = (0.0f32, 0.0f32);
    for j in n..2 * n {
        let (i, d) = (0..n).map(|i| (i, nv.dinh[j].distance(lat(nv.dinh[i])))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        ld = ld.max(d);
        let tr: BTreeMap<u32, f32> = da.hang(i).0.iter().map(|&x| x + b as u32).zip(da.hang(i).1.iter().copied()).collect();
        let ph: BTreeMap<u32, f32> = da.hang(j).0.iter().copied().zip(da.hang(j).1.iter().copied()).collect();
        assert_eq!(tr.keys().collect::<Vec<_>>(), ph.keys().collect::<Vec<_>>(), "da gương đỉnh {j}");
        lw = tr.iter().fold(lw, |m, (k, v)| m.max((v - ph[k]).abs()));
    }
    // Ống cẳng tay+bàn tay trái (12 vòng × 15 tầng = 360 tam giác đầu): hướng so với trục cổ tay → bàn.
    let ong = NhanVat { tam: nv.tam[..360].to_vec(), ..nv.clone() };
    let truc = (nv.khung.duoi(1) - nv.khung.dau(1)).normalize();
    let r = ti_le_ra_ngoai(&ong, nv.khung.dau(1), truc);
    println!("KIEM tay guong: xuong={lx:e} dinh={ld:e} w={lw:e}; ong ban tay trai ra ngoai={r}");
    assert!(lx <= 1e-6 && ld <= 1e-6 && lw <= 1e-6);
}

#[test]
fn kiem_ghi_chu_ky_tu_kho() {
    let kho = "a b=c;d\ne\r%2C,[ghi]+x — Đùi phải ơ ư ẫ\t";
    let ds = vec![
        GhiPhu { loai: kho.into(), tren: "=;".into(), duoi: Some(String::new()), ten: vec!["".into(), kho.into(), ",".into()],
                 he_so: vec![f32::MIN_POSITIVE, 1e-45, f32::MAX, -0.0, 1.0 / 3.0, -7.25e-38], ban_kinh: 1e38,
                 k_ngoai: f32::EPSILON, k_trong: -1e-40,
                 bo_sung: [(kho.to_string(), kho.to_string()), ("bang_k".into(), "0.1;0.2\n0.3".into())].into() , ..Default::default() },
        GhiPhu { loai: "xoan".into(), tren: "cang_tay".into(), duoi: None, ..Default::default() },
    ];
    let mut nv = gia::ong_thu();
    GhiPhu::ghi_vao(&ds, &mut nv);
    let ve = GhiPhu::doc_tu(&nv).unwrap();
    for (a, b) in ds.iter().zip(&ve) {
        assert_eq!((&a.loai, &a.tren, &a.duoi, &a.ten, &a.bo_sung), (&b.loai, &b.tren, &b.duoi, &b.ten, &b.bo_sung));
        let bit = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bit(&a.he_so), bit(&b.he_so));
        assert_eq!(bit(&[a.ban_kinh, a.k_ngoai, a.k_trong]), bit(&[b.ban_kinh, b.k_ngoai, b.k_trong]));
    }
    assert_eq!(ve.len(), 2);
    GhiPhu::them_vao(&ds[1..], &mut nv).unwrap();
    assert_eq!(GhiPhu::doc_tu(&nv).unwrap().len(), 3);
    assert!(nv.ghi_chu[KHOA_GHI_CHU].starts_with("phien_ban=1"));
    println!("KIEM ghi_chu: khu hoi dung tung bit");
}
