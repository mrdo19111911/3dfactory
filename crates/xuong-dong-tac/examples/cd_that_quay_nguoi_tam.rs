//! Chẩn đoán: trọng tâm ngoài đế của `quay_nguoi` — hợp lệ (pha một chân) hay lỗi bộ sinh / thước sai.
//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_quay_nguoi_tam [-- chitiet]` — chỉ in.
//! Mỗi khung: góc hông (yaw), chân chạm, trọng tâm, vượt (mm) theo: (a) bao lồi 2D, (a+) bao lồi + nửa bề ngang bàn
//! `NUA_RONG`, (b) trục z thế giới, (c) trục trước–sau theo hướng hông, (d) trục x thế giới.

use std::path::{Path, PathBuf};
use xuong_dong::de_chan::diem_de;
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::kieu::{m4_sang_d, Ben, BoKhung, TenVrm, M4, V3};
use xuong_dong_do::than_trong_tam::{ngoai_bao_loi, CHAM_SAN_MM};
use xuong_dong_do::trong_tam::trong_tam_the_gioi;
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::ThamSo;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

/// Nửa bề ngang bàn chân thật (m) thêm vào hai bên trục gót–mũi.
const NUA_RONG: f64 = 0.045;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn khung_that() -> BoKhung {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("nạp tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

fn khoang(vals: &[f64], t: f64) -> f64 {
    let (lo, hi) = vals.iter().fold((f64::MAX, f64::MIN), |a, &v| (a.0.min(v), a.1.max(v)));
    ((lo - t).max(t - hi).max(0.0)) * 1000.0
}

#[derive(Default, Clone, Copy)]
struct Tk {
    n: usize,
    a: usize,
    a_max: f64,
    ap: usize,
    ap_max: f64,
    b: usize,
    c: usize,
    c_max: f64,
    d: usize,
}

fn chay(nhan: &str, k: &BoKhung, goc: f64, chitiet: bool) {
    let ra = match danh_sach().into_iter().find(|b| b.ten() == "quay_nguoi").unwrap().sinh(k, &ThamSo::moi(30.0).dat("goc", goc)) {
        Ok(r) => r,
        Err(e) => return println!("{nhan} goc {goc}: lỗi sinh {e}"),
    };
    let ih = k.vrm_xuong(TenVrm::Hips).unwrap();
    let ben = [Ben::Trai, Ben::Phai];
    // điểm tì từng chân: (xương, cục bộ) theo thứ tự gót, đế, ngón
    let ds: Vec<Vec<(usize, V3)>> = ben.iter().map(|&b| {
        let d = diem_de(k, b).unwrap();
        [Some(d.got), Some(d.de), d.dau_ngon].into_iter().flatten()
            .map(|p| (p.xuong, m4_sang_d(k.xuong[p.xuong].nghi).inverse().transform_point3(p.vi_tri))).collect()
    }).collect();
    let (mut hai, mut mot) = (Tk::default(), Tk::default());
    println!("== {nhan} goc {goc}: {} khung", ra.cd.so_khung);
    for f in 0..ra.cd.so_khung {
        let tg: Vec<M4> = the_gioi_d(k, &ra.cd, f);
        let tt = trong_tam_the_gioi(k, &tg);
        let hf = tg[ih].transform_vector3(V3::new(0.0, 0.0, 1.0));
        let yaw = hf.x.atan2(hf.z).to_degrees();
        let (fx, fz) = { let l = (hf.x * hf.x + hf.z * hf.z).sqrt(); (hf.x / l, hf.z / l) };
        let mut cham: Vec<[f64; 2]> = Vec::new();
        let mut rong: Vec<[f64; 2]> = Vec::new();
        let mut chan = [false; 2];
        for (j, d) in ds.iter().enumerate() {
            let w: Vec<V3> = d.iter().map(|(x, c)| tg[*x].transform_point3(*c)).collect();
            let c: Vec<V3> = w.iter().copied().filter(|p| p.y * 1000.0 <= CHAM_SAN_MM).collect();
            if c.is_empty() { continue; }
            chan[j] = true;
            let (g, m) = (w[0], *w.last().unwrap());
            let (ax, az) = (m.x - g.x, m.z - g.z);
            let l = (ax * ax + az * az).sqrt().max(1e-9);
            let (px, pz) = (-az / l * NUA_RONG, ax / l * NUA_RONG);
            for p in &c {
                cham.push([p.x, p.z]);
                rong.push([p.x + px, p.z + pz]);
                rong.push([p.x - px, p.z - pz]);
            }
        }
        if cham.is_empty() { if chitiet { println!("f{f:3} yaw {yaw:+7.1} BAY"); } continue; }
        let p2 = [tt.x, tt.z];
        let a = ngoai_bao_loi(&cham, p2) * 1000.0;
        let ap = ngoai_bao_loi(&rong, p2) * 1000.0;
        let b = khoang(&cham.iter().map(|p| p[1]).collect::<Vec<_>>(), tt.z);
        let c = khoang(&cham.iter().map(|p| p[0] * fx + p[1] * fz).collect::<Vec<_>>(), tt.x * fx + tt.z * fz);
        let d = khoang(&cham.iter().map(|p| p[0]).collect::<Vec<_>>(), tt.x);
        let t = if chan[0] && chan[1] { &mut hai } else { &mut mot };
        t.n += 1;
        if a > 0.0 { t.a += 1; t.a_max = t.a_max.max(a); }
        if ap > 0.0 { t.ap += 1; t.ap_max = t.ap_max.max(ap); }
        if b > 0.0 { t.b += 1; }
        if c > 0.0 { t.c += 1; t.c_max = t.c_max.max(c); }
        if d > 0.0 { t.d += 1; }
        if chan[0] && chan[1] && a > 0.0 && std::env::args().any(|x| x == "chan") {
            for (j, d) in ds.iter().enumerate() {
                let w: Vec<String> = d.iter().map(|(x, c)| { let p = tg[*x].transform_point3(*c); format!("({:+.3},{:+.3},y{:.3})", p.x, p.z, p.y) }).collect();
                println!("      chân {j}: gót/đế/ngón {}", w.join(" "));
            }
            let hp = tg[ih].w_axis;
            println!("      hông ({:+.3},{:+.3}) cao {:.3}", hp.x, hp.z, hp.y);
        }
        if chitiet || a > 0.0 {
            println!("f{f:3} yaw {yaw:+7.1} chạm {} tt({:+.3},{:+.3}) a {a:6.1} a+ {ap:6.1} b {b:6.1} c {c:6.1} d {d:6.1}",
                match chan { [true, true] => "LR", [true, false] => "L ", [false, true] => " R", _ => "--" }, tt.x, tt.z);
        }
    }
    for (ten, t) in [("hai chân", hai), ("một chân", mot)] {
        println!("  {ten}: {} khung xét; ngoài a {} (max {:.0}) | a+ {} (max {:.0}) | b {} | c {} (max {:.0}) | d {}", t.n, t.a, t.a_max, t.ap, t.ap_max, t.b, t.c, t.c_max, t.d);
    }
}

fn main() {
    let chitiet = std::env::args().any(|a| a == "chitiet");
    let that = khung_that();
    let gia = khung_gia(0, true, &[]);
    for goc in [90.0, -90.0, 180.0] {
        chay("GIẢ", &gia, goc, chitiet);
        chay("THẬT", &that, goc, chitiet);
    }
}
