//! Mốc cho "chồng theo mắt" (Δy), D1 (chất lượng f trên chính đỉnh đầu mẫu, theo vùng), D5 (lệch còn lại sau chồng).
//! Mắt nhân vật / đầu mẫu lấy đúng cách `chan_toc_dau_mau.rs`; vùng như `buoc0::vung`.
use xuong_app::ghep::mat_mi;
use xuong_kieu::kieu::Vec3;
use xuong_va_cham::kieu::TruongKc;

use super::buoc0::vung;
use super::chung::Chung;
use super::xuyen_tam::{tia, BangXuyenTam, Doi};
use crate::scc::{boi, Boi};

pub struct Moc {
    pub dy: f32,
    pub mat_nv: f32,
    pub mat_m: f32,
    pub cam: (f32, f32),
    pub dinh: (f32, f32),
    pub boi: Boi,
    pub tam_cau: Vec3,
    pub tam_mat: Vec3,
}

fn j3(j: &serde_json::Value) -> Vec3 {
    Vec3::new(j[0].as_f64().unwrap() as f32, j[1].as_f64().unwrap() as f32, j[2].as_f64().unwrap() as f32)
}

pub fn moc(c: &Chung) -> Moc {
    let goc = &c.goc;
    let ncm = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(goc)).expect("nạp Antonia");
    let mat = xuong_nguon::doc_mat::nap(&xuong_nguon::kieu::NguonMat::mac_dinh(goc), &ncm).expect("dữ liệu mặt");
    let pm = mat_mi::nap(goc, &ncm, &mat.khop).expect("chia mặt");
    let cau: Vec<f32> = pm.tam[1].iter().flatten().map(|&i| c.nv.dinh[i as usize].y).collect();
    let mat_nv = cau.iter().sum::<f32>() / cau.len() as f32;
    let b = boi(goc, &ncm, &c.nv);
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(goc.join("xuong/_log/dot_1812g/chan_toc/moc_dau_mau.json")).unwrap()).unwrap();
    let (lo_j, hi_j) = (j3(&j["hop_dau"][0]), j3(&j["hop_dau"][1]));
    let inv = c.m.inverse();
    let (lo, hi) = c.dm_m.dinh.iter().map(|p| inv.transform_point3(*p)).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p)));
    let he = (hi - lo) / (hi_j - lo_j);
    let dat = |p: Vec3| c.m.transform_point3(lo + (p - lo_j) * he).y;
    let mat_m = (dat(j3(&j["helper_l_eye"])) + dat(j3(&j["helper_r_eye"]))) / 2.0;
    let y0 = |k: &str| dat(Vec3::new(0.0, j[k].as_f64().unwrap() as f32, 0.0));
    let (lo_h, hi_h) = c.hop;
    let r_d = 0.25 * ((hi_h.x - lo_h.x) + (hi_h.z - lo_h.z));
    let tam_cau = Vec3::new(0.5 * (lo_h.x + hi_h.x), hi_h.y - r_d, 0.5 * (lo_h.z + hi_h.z));
    Moc {
        dy: mat_nv - mat_m,
        mat_nv,
        mat_m,
        cam: (b.dau.moc.cam, y0("cam")),
        dinh: (b.dau.moc.y(1.0), y0("dinh")),
        tam_cau,
        tam_mat: Vec3::new(tam_cau.x, mat_nv, tam_cau.z),
        boi: b,
    }
}

/// (trung vị, p90, lớn nhất) của |d| và TB có dấu, mm.
fn tk(d: &[f32]) -> String {
    let mut a: Vec<f32> = d.iter().map(|x| x.abs()).collect();
    a.sort_by(f32::total_cmp);
    let q = |f: f32| a.get(((a.len() as f32 - 1.0) * f) as usize).copied().unwrap_or(f32::NAN) * 1e3;
    format!("{}\t{:+.2}\t{:.2}\t{:.2}\t{:.2}", a.len(), d.iter().sum::<f32>() / d.len().max(1) as f32 * 1e3, q(0.5), q(0.9), q(1.0))
}

/// D1: đỉnh đầu mẫu (sau M) → [+Δy] → [R] → |kc tới da nhân vật|. Vùng 0..3 như buoc0, 4 = mặt / tai (không phải da đầu, trên cằm mẫu).
pub fn d1(c: &Chung, mc: &Moc, ten: &str, dy: f32, r: Option<&BangXuyenTam>) -> String {
    let top = c.dm_m.dinh.iter().fold(f32::MIN, |a, p| a.max(p.y));
    let mut d: [Vec<f32>; 6] = Default::default();
    for &p in &c.dm_m.dinh {
        let v = match vung(p, c.hop, top) {
            Some(v) => v,
            None if p.y > mc.cam.1 + 0.01 => 4,
            None => continue,
        };
        let mut q = [p + Vec3::Y * dy];
        if let Some(b) = r {
            b.ap(&mut q);
        }
        let k = c.kc.kc(q[0]).0;
        d[v].push(k);
        if v < 4 {
            d[5].push(k);
        }
    }
    let ten_v = ["dinh", "tran", "ben", "gay", "mat_tai", "DA_DAU"];
    (0..6).map(|v| format!("{ten}\t{}\t{}\n", ten_v[v], tk(&d[v]))).collect()
}

/// D5: lệch còn lại sau chồng theo mắt (mm; dương = nhân vật cao / rộng hơn mẫu).
pub fn d5(c: &Chung, mc: &Moc) -> String {
    let mau = Doi(&c.kc_m, Vec3::Y * mc.dy);
    let mut s = format!(
        "mat nv {:.4} m, mat mau (sau M) {:.4} m => dy {:+.1} mm\ncam: nv - mau truoc {:+.1}, sau chong {:+.1} mm\ndinh: nv - mau truoc {:+.1}, sau chong {:+.1} mm\ntam cau {:?}\n",
        mc.mat_nv, mc.mat_m, mc.dy * 1e3, (mc.cam.0 - mc.cam.1) * 1e3, (mc.cam.0 - mc.cam.1 - mc.dy) * 1e3, (mc.dinh.0 - mc.dinh.1) * 1e3, (mc.dinh.0 - mc.dinh.1 - mc.dy) * 1e3, mc.tam_cau
    );
    let hs = [("dinh", Vec3::Y), ("tran 30", Vec3::new(0.0, 0.5, 0.866)), ("tai trai", Vec3::X), ("tai phai", -Vec3::X), ("ben tren tai", Vec3::new(0.866, 0.5, 0.0)), ("gay -30", Vec3::new(0.0, -0.5, -0.866)), ("sau 0", -Vec3::Z), ("cam -60", Vec3::new(0.0, -0.866, 0.5))];
    for (ten, h) in hs {
        let (a, b) = (tia(&mau, mc.tam_cau, h, 0.25), tia(&c.kc, mc.tam_cau, h, 0.25));
        let a0 = tia(&c.kc_m, mc.tam_cau, h, 0.25);
        let f = |x: Option<f32>, y: Option<f32>| x.zip(y).map_or("-".into(), |(x, y)| format!("{:+.1}", (y - x) * 1e3));
        s += &format!("tia {ten}: r_B - r_A truoc {} mm, sau chong {} mm\n", f(a0, b), f(a, b));
    }
    s
}
