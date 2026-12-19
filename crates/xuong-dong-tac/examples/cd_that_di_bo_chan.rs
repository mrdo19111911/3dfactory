//! Chẩn đoán DONG-8.1: di_bo vượt giới hạn Foot/Toes ở khung thật — khung nào, pha nào, trục nào.
//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_di_bo_chan` — chỉ in, không ghi file.

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::goc_khop;
use xuong_dong::huong::q_sang_d;
use xuong_dong_tac::kieu::*;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn khung_that() -> BoKhung {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let goc: PathBuf = goc;
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("nạp tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

/// Mức gần biên nhất (độ, dương = vượt) của Foot/Toes/LowerLeg/UpperLeg trên mọi khung; in chi tiết khung vượt > -0,3.
fn bao(ten: &str, k: &BoKhung, ra: &DongTacRa, chi_tiet: bool) {
    let bang = bang_gioi_han();
    let n = ra.cd.so_khung;
    println!("[{ten}] {n} khung");
    for t in [TenVrm::LeftFoot, TenVrm::LeftToes, TenVrm::LeftLowerLeg, TenVrm::RightFoot, TenVrm::RightToes, TenVrm::RightLowerLeg] {
        let (Some(i), Some(gh)) = (k.vrm_xuong(t), bang.iter().find(|g| g.ten == t)) else { continue };
        let bien = [gh.xoan, gh.gap, gh.dang];
        let mut sat = f64::MIN;
        for f in 0..n {
            let g = goc_khop(k, gh, i, q_sang_d(ra.cd.xoay[ra.cd.o(f, i)]));
            for a in 0..3 {
                let v = (bien[a].0 - g[a]).max(g[a] - bien[a].1);
                sat = sat.max(v);
                if chi_tiet && v > -0.3 {
                    let ben = if t.ten().starts_with("left") { Ben::Trai } else { Ben::Phai };
                    let u = xuong_dong_tac::di_bo::chan::pha_ben(ben, f as f64 / n as f64).rem_euclid(1.0);
                    let ch: Vec<&str> = ra.cham.iter().filter(|c| c.ben == ben && if c.tu <= c.den { (c.tu..=c.den).contains(&f) } else { f >= c.tu || f <= c.den }).map(|c| c.diem).collect();
                    println!("  {:<13} khung {f:3} u {u:.3} trục {:<5} góc {:+7.2} biên [{:+.1},{:+.1}] vượt {v:+.2}; chạm {ch:?}",
                        t.ten(), ["xoắn", "gập", "dạng"][a], g[a], bien[a].0, bien[a].1);
                }
            }
        }
        println!("  {:<13} sát biên nhất {sat:+.3}° (dương = vượt; nhánh mới chạy nếu > -0,3)", t.ten());
    }
}

/// Các ca golden di_bo (khung + tham số trong tệp vàng): sát biên chân.
fn vang() {
    for ca in ["di_bo_p1_tai_cho_chot_sau", "di_bo_p2_tai_cho_chot_sau", "di_bo_p3_tai_cho_chot_sau", "di_bo_h0_thieu_chot_sau", "di_bo_h1_ngon_chot_sau"] {
        let Ok(Some(v)) = xuong_vang::nap::nap("dong", ca) else { println!("{ca}: không nạp được"); continue };
        let ten = v.chuoi("vao.khung.ten").unwrap();
        let cha: Vec<Option<usize>> = v.i64("vao.khung.cha").unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect();
        let a = v.f64("vao.khung.nghi").unwrap();
        let nghi: Vec<M4> = (0..ten.len()).map(|i| M4::from_cols_slice(&a[16 * i..16 * i + 16]).transpose()).collect();
        let vt = v.chuoi("vao.khung.vrm_ten").unwrap();
        let vx = v.i64("vao.khung.vrm_xuong").unwrap();
        let tv: Vec<(TenVrm, usize)> = vt.iter().zip(&vx).filter_map(|(t, &i)| Some((TenVrm::tu_ten(t)?, i as usize))).collect();
        let k = xuong_dong::gia::khung_tu_nghi(&ten, &cha, &nghi, &v.f64("vao.khung.dai").unwrap(), &tv).unwrap();
        let s = &v.chuoi("vao.tham_so_json").unwrap()[0];
        println!("{ca}: {s}");
        let lay = |key: &str, md: f64| s.find(&format!("\"{key}\":")).map_or(md, |i| s[i + key.len() + 3..].split([',', '}']).next().unwrap().trim().parse().unwrap());
        let ts = ThamSoDiBo { toc_do: lay("toc_do", 1.2), sai_buoc: lay("sai_buoc", 0.65), fps: lay("fps", 30.0), tai_cho: true, goi_tru: false };
        bao(ca, &k, &xuong_dong_tac::di_bo::di_bo(&k, &ts).unwrap(), std::env::args().any(|a| a == "vang"));
    }
}

fn main() {
    vang();
    let that = khung_that();
    let gia = khung_gia(0, true, &[]);
    let th = ThamSo::moi(30.0);
    bao("di_bo THẬT", &that, &DiBo.sinh(&that, &th).unwrap(), true);
    bao("di_bo giả", &gia, &DiBo.sinh(&gia, &th).unwrap(), false);
    for s in [0.75, 0.80, 0.85] {
        for (nhan, k) in [("giả", &gia), ("THẬT", &that)] {
            let ct = std::env::args().any(|a| a == format!("{s}"));
            bao(&format!("di_bo sải {s} {nhan}"), k, &DiBo.sinh(k, &ThamSo::moi(30.0).dat("sai_buoc", s)).unwrap(), ct);
        }
    }
}
