//! Ảnh môi nghỉ TRƯỚC/SAU gỡ cặp môi cài sẵn (`go_cai`), không cần Blender: ghi vào `xuong/kiem/anh_moi/go_cai/`
//! - `moi_truoc.obj`, `moi_sau.obj`: tam giác vùng môi (nhóm `moi_tren`, `moi_duoi`, `dinh_khoe` = hai nhãn);
//! - `lat_cat.png`: lát cắt dọc (mặt phẳng ngang-miệng = hằng) ở giữa môi (u = 0) và gần hai khoé (u = ±0,8);
//!   hàng trên khung 14 mm, hàng dưới phóng to 3 mm quanh khe môi. Màu: nhạt = trước, đậm = sau; đỏ = môi trên,
//!   xanh = môi dưới, tím = tam giác hai nhãn (dải dính gần khoé).
//!
//! Chạy: `cargo test -p xuong-mat-vung --release --test anh_moi_that -- --nocapture`.

#[allow(dead_code)]
mod do_cat;
#[allow(dead_code)]
mod do_moi;
mod nap_moi;

use std::fmt::Write as _;
use std::path::PathBuf;
use xuong_kieu::kieu::{LoaiBe, Vec3};
use xuong_kieu::vat_lieu::AnhRgba8;
use xuong_mat_vung::go_cai_moi::{go_cai_nhan_vat, nhan_moi, tam_theo_loai, NhanMoi};
use xuong_mat_vung::moi_dung::moc_tu_khop;

const O: u32 = 500;

fn thu_muc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/go_cai")
}

/// Nhóm của tam giác: 0 môi trên, 1 môi dưới, 2 hai nhãn.
fn nhom(nm: &NhanMoi, t: &[u32; 3]) -> usize {
    nhom_nhan(&nm.nhan, t)
}

fn nhom_nhan(nhan: &[u8], t: &[u32; 3]) -> usize {
    let l = t.map(|i| nhan[i as usize]);
    if l.iter().all(|&x| x == 1) { 0 } else if l.iter().all(|&x| x == 2) { 1 } else { 2 }
}

fn ghi_obj(ten: &str, p: &[Vec3], tam: &[[u32; 3]], nm: &NhanMoi) {
    let mut s = String::from("# vùng môi (mét, glTF)\n");
    p.iter().for_each(|v| { let _ = writeln!(s, "v {} {} {}", v.x, v.y, v.z); });
    for (g, ten_g) in ["moi_tren", "moi_duoi", "dinh_khoe"].iter().enumerate() {
        let _ = writeln!(s, "g {ten_g}");
        tam.iter().filter(|t| nhom(nm, t) == g).for_each(|t| { let _ = writeln!(s, "f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1); });
    }
    std::fs::write(thu_muc().join(ten), s).expect("ghi obj");
}

/// Đoạn cắt của tam giác với mặt phẳng (p − c)·ex = x0, toạ độ (trước, lên) trong khung miệng (m) + nhóm.
fn lat(p: &[Vec3], tam: &[[u32; 3]], nm: &NhanMoi, c: Vec3, ex: Vec3, x0: f32) -> Vec<([f32; 2], [f32; 2], usize)> {
    lat_nhan(p, tam, &nm.nhan, nm.len, c, ex, x0)
}

fn lat_nhan(p: &[Vec3], tam: &[[u32; 3]], nhan: &[u8], len: Vec3, c: Vec3, ex: Vec3, x0: f32) -> Vec<([f32; 2], [f32; 2], usize)> {
    let ez = ex.cross(len);
    let k = |q: Vec3| [(q - c).dot(ez), (q - c).dot(len)];
    tam.iter().filter_map(|t| {
        let q = t.map(|i| p[i as usize]);
        let d = q.map(|v| (v - c).dot(ex) - x0);
        let mut cat = Vec::new();
        for j in 0..3 {
            let (a, b) = (j, (j + 1) % 3);
            if (d[a] < 0.0) != (d[b] < 0.0) {
                cat.push(k(q[a] + (q[b] - q[a]) * (d[a] / (d[a] - d[b]))));
            }
        }
        (cat.len() == 2).then(|| (cat[0], cat[1], nhom_nhan(nhan, t)))
    }).collect()
}

/// Vẽ đoạn vào khung ô (ox, oy) cỡ O, cửa sổ tâm `tam` (m) rộng `rong` (m).
fn ve(a: &mut AnhRgba8, ox: u32, oy: u32, tam: [f32; 2], rong: f32, ds: &[([f32; 2], [f32; 2], usize)], mau: [[u8; 3]; 3]) {
    let s = O as f32 / rong;
    let px = |q: [f32; 2]| ((q[0] - tam[0]) * s + O as f32 * 0.5, O as f32 * 0.5 - (q[1] - tam[1]) * s);
    for (p0, p1, g) in ds {
        let ((x0, y0), (x1, y1)) = (px(*p0), px(*p1));
        let n = ((x1 - x0).abs().max((y1 - y0).abs()).ceil() as usize).clamp(1, 4 * O as usize);
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            if x >= 0.0 && y >= 0.0 && (x as u32) < O && (y as u32) < O {
                let o = (((oy + y as u32) * a.rong + ox + x as u32) * 4) as usize;
                a.dl[o..o + 3].copy_from_slice(&mau[*g]);
            }
        }
    }
}

#[test]
fn anh_lat_cat_truoc_sau() {
    let (Some(du), Some(chan)) = (nap_moi::nap_tho(), nap_moi::tam_rang_luoi()) else { return };
    let nen = &du.nv.dinh;
    let g = go_cai_nhan_vat(&du.nv, &du.khop, &chan).expect("gỡ cài");
    let sau: Vec<Vec3> = nen.iter().zip(&g.delta).map(|(a, b)| *a + *b).collect();
    let tam = tam_theo_loai(&du.nv, &[LoaiBe::Da]);
    let moc = moc_tu_khop(&du.khop, nen).expect("mốc");
    let nm = nhan_moi(nen, &tam, &moc).expect("nhãn");
    let vung: Vec<[u32; 3]> = tam.iter().filter(|t| t.iter().all(|&i| nm.nhan[i as usize] > 0)).copied().collect();
    std::fs::create_dir_all(thu_muc()).expect("thư mục");
    ghi_obj("moi_truoc.obj", nen, &vung, &nm);
    ghi_obj("moi_sau.obj", &sau, &vung, &nm);
    let (c, ex) = ((moc.khoe[0] + moc.khoe[1]) * 0.5, (moc.khoe[0] - moc.khoe[1]).normalize());
    let mut a = AnhRgba8 { rong: 3 * O, cao: 2 * O, dl: vec![255; (3 * O * 2 * O * 4) as usize], srgb: true };
    let nhat = [[245, 160, 160], [150, 180, 245], [210, 170, 230]];
    let dam = [[190, 0, 0], [0, 40, 200], [120, 0, 150]];
    for (cot, u) in [-0.8f32, 0.0, 0.8].iter().enumerate() {
        let x0 = u * 0.5 * nm.rong;
        let (d0, d1) = (lat(nen, &vung, &nm, c, ex, x0), lat(&sau, &vung, &nm, c, ex, x0));
        // Tâm khung: điểm giữa khe (trung bình hai đầu đoạn hai môi gần nhau nhất, lưới sau).
        let gan = d1.iter().filter(|x| x.2 == 0).flat_map(|x| d1.iter().filter(|y| y.2 == 1).map(move |y| (x.0, y.0))).min_by(|p, q| {
            let d = |(a, b): ([f32; 2], [f32; 2])| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
            d(*p).total_cmp(&d(*q))
        });
        let tam_khe = gan.map_or([0.0, 0.0], |(p, q)| [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5]);
        for (hang, rong) in [(0u32, 0.014f32), (1, 0.003)] {
            let (ox, oy) = (cot as u32 * O, hang * O);
            ve(&mut a, ox, oy, tam_khe, rong, &d0, nhat);
            ve(&mut a, ox, oy, tam_khe, rong, &d1, dam);
        }
        println!("u {u:+.1}: {} đoạn trước, {} đoạn sau, tâm khe (trước, lên) = ({:.2}, {:.2}) mm", d0.len(), d1.len(), tam_khe[0] * 1e3, tam_khe[1] * 1e3);
    }
    let png = xuong_anh::png::ghi_png(&a).expect("mã hoá png");
    std::fs::write(thu_muc().join("lat_cat.png"), png).expect("ghi png");
    println!("đã ghi {}", thu_muc().display());
}

/// Bề dày dải khoé trong lát (m): bề cao (trục lên) của phần mặt ngoài — các đầu đoạn trước hơn (điểm trước nhất − 3 mm).
fn day_lat(ds: &[([f32; 2], [f32; 2], usize)]) -> f32 {
    let truoc = ds.iter().flat_map(|x| [x.0[0], x.1[0]]).fold(f32::MIN, f32::max);
    let len: Vec<f32> = ds.iter().flat_map(|x| [x.0, x.1]).filter(|q| q[0] > truoc - 3e-3).map(|q| q[1]).collect();
    len.iter().fold(f32::MIN, |a, &b| a.max(b)) - len.iter().fold(f32::MAX, |a, &b| a.min(b))
}

/// MAT-5.7 (không ngưỡng — chỉ số + ảnh): dải khoé ở jawOpen 1 + mouthClose 1 (ép dẹt) so lưới nghỉ, lát dọc ở
/// u = ±0,8, ±0,9 → `xuong/kiem/anh_moi/khoe_dong/lat_khoe.png` (nhạt = nghỉ, đậm = Close; đỏ trên, xanh dưới, tím
/// hai nhãn; khung 24 mm) + bề dày mặt ngoài (bề cao phần trước nhất 3 mm) trước/sau.
#[test]
fn anh_khoe_dong() {
    let Some(ca) = do_moi::ca::dung(1.0, Vec3::ZERO) else { return };
    use xuong_mat::kieu::NutArkit::{JawOpen, MouthClose};
    let (h, nen) = (&ca.h, ca.nen());
    let dc = do_cat::DoCat::moi(nen, &ca.tam_da, h.khoe, [h.giua_tren, h.giua_duoi]);
    let p = ca.ap(&[(JawOpen, 1.0), (MouthClose, 1.0)]);
    let vung: Vec<[u32; 3]> = ca.tam_da.iter().filter(|t| t.iter().all(|&i| dc.nhan[i as usize] > 0)).copied().collect();
    let thu = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/khoe_dong");
    std::fs::create_dir_all(&thu).expect("thư mục");
    let mut a = AnhRgba8 { rong: 4 * O, cao: O, dl: vec![255; (4 * O * O * 4) as usize], srgb: true };
    let (nhat, dam) = ([[245, 160, 160], [150, 180, 245], [210, 170, 230]], [[190, 0, 0], [0, 40, 200], [120, 0, 150]]);
    for (cot, u) in [-0.9f32, -0.8, 0.8, 0.9].iter().enumerate() {
        let x0 = u * 0.5 * h.rong;
        let (d0, d1) = (lat_nhan(nen, &vung, &dc.nhan, h.truc[1], h.tam, h.truc[0], x0), lat_nhan(&p, &vung, &dc.nhan, h.truc[1], h.tam, h.truc[0], x0));
        let n = (2 * d0.len()).max(1) as f32;
        let tam = d0.iter().fold([0.0f32; 2], |s, x| [s[0] + (x.0[0] + x.1[0]) / n, s[1] + (x.0[1] + x.1[1]) / n]);
        ve(&mut a, cot as u32 * O, 0, tam, 0.024, &d0, nhat);
        ve(&mut a, cot as u32 * O, 0, tam, 0.024, &d1, dam);
        let (y0, y1) = (day_lat(&d0), day_lat(&d1));
        println!("u {u:+.1}: dày dải khoé (mặt ngoài) nghỉ {:.2} mm → Close 1 {:.2} mm (×{:.2})", y0 * 1e3, y1 * 1e3, y1 / y0.max(1e-9));
    }
    std::fs::write(thu.join("lat_khoe.png"), xuong_anh::png::ghi_png(&a).expect("mã hoá png")).expect("ghi png");
    println!("đã ghi {}", thu.display());
}
