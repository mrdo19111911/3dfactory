//! Chẩn đoán DONG-8.1: vì sao CHÂN khung thật FAIL (trượt đứng nghỉ; giới hạn Foot/LowerLeg ở chay, ngồi, thử biên độ).
//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_chan` — chỉ in, không ghi file, không sửa gì.

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::goc_khop;
use xuong_dong::huong::q_sang_d;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::chim::{diem_ti, DiemTi, quy_dao, the_gioi_moi_khung};
use xuong_dong_do::truot::{do_truot_chi_tiet, truot_quy_dao};
use xuong_dong_do::kieu::{nguong_cho, ve_nguoi_que};
use xuong_dong_tac::dung_nghi::{tam_chan, GOI_NGHI};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::*;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn khung_that() -> BoKhung {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("nạp tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

fn p(v: glam::Vec3) -> String {
    format!("({:+.3},{:+.3},{:+.3})", v.x, v.y, v.z)
}

/// Hình học chân nghỉ một bên: đầu/đuôi từng xương, độ nghiêng Foot, độ cao cổ chân, dài Foot/Toes, trục khớp Foot.
fn hinh_hoc(ten: &str, k: &BoKhung, ben: Ben) {
    println!("--- {ten} ({ben:?}), {} xương ---", k.so_xuong());
    for t in [TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, TenVrm::LeftFoot, TenVrm::LeftToes] {
        match k.vrm_xuong(theo_ben(ben, t)) {
            Some(i) => {
                let d = (k.duoi(i) - k.dau(i)).normalize();
                println!("  {:<14} dau {} duoi {} dai {:.3} | nghiêng-xuống-so-với-ngang {:+.1}° ngang-lệch-Z {:+.1}°",
                    t.ten(), p(k.dau(i)), p(k.duoi(i)), k.xuong[i].dai, (-d.y).asin().to_degrees(), d.x.atan2(-d.z).to_degrees());
            }
            None => println!("  {:<14} KHÔNG CÓ", t.ten()),
        }
    }
    if let (Some(f), Some(l)) = (k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)), k.vrm_xuong(theo_ben(ben, TenVrm::LeftLowerLeg))) {
        let dl = (k.duoi(l) - k.dau(l)).normalize();
        let df = (k.duoi(f) - k.dau(f)).normalize();
        println!("  góc cẳng-bàn chân nghỉ (giữa 2 hướng xương): {:.1}°; mắt cá cao {:.3} m", dl.dot(df).clamp(-1.0, 1.0).acos().to_degrees(), k.dau(f).y);
    }
    if let Ok(b) = diem_de(k, ben) {
        println!("  điểm tì nghỉ: gót {:?} đế {:?} đầu ngón {:?}", b.got.vi_tri, b.de.vi_tri, b.dau_ngon.map(|d| d.vi_tri));
    }
    if let Some(t) = tra_gioi_han(theo_ben(ben, TenVrm::LeftFoot)) {
        println!("  bảng Foot: xoắn {:?} gập {:?} dạng {:?}", t.xoan, t.gap, t.dang);
    }
}

/// Mức vượt từng trục của các xương chân: (xương, trục) -> (số khung vượt, khung đầu, khung xấu nhất, góc, biên, vượt).
fn bao_vuot(ten: &str, k: &BoKhung, ra: &DongTacRa) {
    let bang = bang_gioi_han();
    println!("[{ten}] góc khớp chân vượt biên (mọi khung, mọi trục, KHÔNG lọc ngưỡng 0,5°):");
    let mut co = false;
    for t in [TenVrm::LeftFoot, TenVrm::RightFoot, TenVrm::LeftLowerLeg, TenVrm::RightLowerLeg, TenVrm::LeftToes, TenVrm::RightToes] {
        let (Some(i), Some(gh)) = (k.vrm_xuong(t), bang.iter().find(|g| g.ten == t)) else { continue };
        let bien = [gh.xoan, gh.gap, gh.dang];
        let mut st: [(usize, usize, f64, f64, f64, f64); 3] = [(0, 0, 0.0, 0.0, 0.0, 0.0); 3];
        for f in 0..ra.cd.so_khung {
            let g = goc_khop(k, gh, i, q_sang_d(ra.cd.xoay[ra.cd.o(f, i)]));
            for a in 0..3 {
                let v = (bien[a].0 - g[a]).max(g[a] - bien[a].1).max(0.0);
                if v > 1e-9 {
                    let s = &mut st[a];
                    if s.0 == 0 { s.1 = f; }
                    s.0 += 1;
                    if v > s.5 { *s = (s.0, s.1, f as f64, g[a], if g[a] > bien[a].1 { bien[a].1 } else { bien[a].0 }, v); }
                }
            }
        }
        for (a, s) in st.iter().enumerate().filter(|(_, s)| s.0 > 0) {
            co = true;
            println!("  {:<13} trục {:<5} vượt {:.2}° (góc {:+.2}° so biên {:+.1}°) tại khung {}; {} khung vượt, từ khung {}",
                t.ten(), ["xoắn", "gập", "dạng"][a], s.5, s.3, s.4, s.2, s.0, s.1);
        }
    }
    if !co { println!("  (không vượt)"); }
    if let Some(d) = ra.cd.meta.get("doan") { println!("  meta doan: {}", &d[..d.len().min(400)]); }
}

/// Trượt chi tiết của từng khoảng chạm + độ lệch cổ chân + dao động hông.
fn truot_chi_tiet(k: &BoKhung, ra: &DongTacRa) {
    let ct = do_truot_chi_tiet(k, ra);
    println!("[dung_nghi] trượt max {:.3} mm tại {:?} khung {}", ct.truot_mm, ct.cham.as_ref().map(|c| (c.ben, c.diem)), ct.khung);
    let tg = the_gioi_moi_khung(k, &ra.cd);
    let ds: Vec<(Ben, DiemTi)> = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| diem_ti(k, b).into_iter().map(move |d| (b, d))).collect();
    for c in &ra.cham {
        let Some((_, d)) = ds.iter().find(|(b, d)| *b == c.ben && d.ten == c.diem) else { continue };
        let qd = quy_dao(&tg, d);
        let pts: Vec<_> = (c.tu..=c.den.min(qd.len() - 1)).map(|g| qd[g]).collect();
        let (m, i) = truot_quy_dao(&pts, V3::ZERO);
        let (ymin, ymax) = pts.iter().fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q.y), a.1.max(q.y)));
        let dv = pts[i] - pts[0];
        println!("  {:?} {:<8} trượt {:6.3} mm (dời x {:+.3} z {:+.3} mm tại khung {}); y {:+.2}..{:+.2} mm", c.ben, c.diem, m * 1000.0, dv.x * 1e3, dv.z * 1e3, i, ymin * 1e3, ymax * 1e3);
    }
    let h = k.vrm_xuong(TenVrm::Hips).unwrap();
    let hp: Vec<V3> = (0..ra.cd.so_khung).map(|f| the_gioi_d(k, &ra.cd, f)[h].w_axis.truncate()).collect();
    let r = |g: fn(&V3) -> f64| hp.iter().map(g).fold(f64::MIN, f64::max) - hp.iter().map(g).fold(f64::MAX, f64::min);
    println!("  hông dao động: x {:.1} mm, y {:.1} mm, z {:.1} mm; meta ben_tru {:?}", r(|v| v.x) * 1e3, r(|v| v.y) * 1e3, r(|v| v.z) * 1e3, ra.cd.meta.get("ben_tru"));
    for ben in [Ben::Trai, Ben::Phai] {
        let Some(fi) = k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)) else { continue };
        let tgf: Vec<V3> = (0..ra.cd.so_khung).map(|f| the_gioi_d(k, &ra.cd, f)[fi].w_axis.truncate()).collect();
        let (m, _) = truot_quy_dao(&tgf, V3::ZERO);
        let dy = tgf.iter().map(|v| v.y).fold(f64::MIN, f64::max) - tgf.iter().map(|v| v.y).fold(f64::MAX, f64::min);
        let w0 = the_gioi_d(k, &ra.cd, 0)[fi];
        let rest = k.dau(fi).as_dvec3();
        println!("  cổ chân {ben:?}: dời ngang max {:.3} mm, dao động y {:.3} mm; khung0 lệch đích nghỉ {:.1} mm (độ cao {:.3} vs nghỉ {:.3})",
            m * 1e3, dy * 1e3, (w0.w_axis.truncate() - rest).length() * 1e3, w0.w_axis.y, rest.y);
    }
}


/// Tư thế dọc (độ, +: hướng xương xoay về phía +Z so với nghỉ) của hướng xương thế giới ở khung `f`, so với nghỉ.
fn lech_doc(k: &BoKhung, cd: &ChuyenDong, f: usize, i: usize) -> f64 {
    let pitch = |m: &M4| { let d = m.y_axis.truncate().normalize(); d.z.atan2(-d.y).to_degrees() };
    pitch(&the_gioi_d(k, cd, f)[i]) - pitch(&the_gioi_d(k, &ChuyenDong::nghi(k, 1, 30.0, "n"), 0)[i])
}

/// Khung Foot có gập lớn nhất: góc cẳng chân, bàn chân (so nghỉ, thế giới), gập cổ chân, gối.
fn phan_tich_gap(ten: &str, k: &BoKhung, ra: &DongTacRa) {
    let bang = bang_gioi_han();
    for ben in [Ben::Trai] {
        let (fi, li) = (k.vrm_xuong(theo_ben(ben, TenVrm::LeftFoot)).unwrap(), k.vrm_xuong(theo_ben(ben, TenVrm::LeftLowerLeg)).unwrap());
        let (gf, gl) = (bang.iter().find(|g| g.ten == theo_ben(ben, TenVrm::LeftFoot)).unwrap(), bang.iter().find(|g| g.ten == theo_ben(ben, TenVrm::LeftLowerLeg)).unwrap());
        let gap = |f: usize| goc_khop(k, gf, fi, q_sang_d(ra.cd.xoay[ra.cd.o(f, fi)]))[1];
        let fm = (0..ra.cd.so_khung).max_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap();
        let goi = goc_khop(k, gl, li, q_sang_d(ra.cd.xoay[ra.cd.o(fm, li)]))[1];
        let ct = |f: usize, t: &str| ra.cham.iter().filter(|c| c.ben == ben && c.diem == t && (c.tu..=c.den).contains(&f)).count();
        println!("  {ten} {ben:?}: gập Foot max {:+.2}° ở khung {fm}/{}: cẳng chân lệch thế giới {:+.1}°, bàn chân {:+.1}°, gối gập {:+.1}°; chạm gót {} đế {}",
            gap(fm), ra.cd.so_khung, lech_doc(k, &ra.cd, fm, li), lech_doc(k, &ra.cd, fm, fi), goi, ct(fm, DIEM_GOT), ct(fm, DIEM_DE));
    }
}

/// Dựng lại lựa chọn chân nghỉ của đứng nghỉ: khoảng cần, khoảng đạt được, nhón, dao động khoảng háng→cổ chân.
fn nghi_chan(k: &BoKhung, ra: &DongTacRa) {
    let nghi = Ben::Phai;
    let can = tam_chan(k, nghi, GOI_NGHI).unwrap();
    let ful = tam_chan(k, nghi, 0.0).unwrap();
    let iu = k.vrm_xuong(theo_ben(nghi, TenVrm::LeftUpperLeg)).unwrap();
    let fi = k.vrm_xuong(theo_ben(nghi, TenVrm::LeftFoot)).unwrap();
    let kc: Vec<f64> = (0..ra.cd.so_khung).map(|f| { let w = the_gioi_d(k, &ra.cd, f); (w[fi].w_axis - w[iu].w_axis).truncate().length() }).collect();
    let (mn, mx) = kc.iter().fold((f64::MAX, f64::MIN), |a, &x| (a.0.min(x), a.1.max(x)));
    let hang = (0..ra.cd.so_khung).map(|f| the_gioi_d(k, &ra.cd, f)[iu].w_axis.truncate()).sum::<V3>() / ra.cd.so_khung as f64;
    let xa = |them: f64, goc: f64| {
        let mui = mui_nghi(k, nghi).unwrap() + (0.06 + them) * TRUOC + 0.02 * dau_ben(nghi) * TRAI;
        (ban_chan_tu_mui(k, nghi, &[mui], &[goc], &[1.0]).unwrap().co_chan[0] - hang).length()
    };
    println!("  chân nghỉ: dài tối đa háng-cổ chân {ful:.4}; cần cho gối 17° {can:.4}; xa(them=0,nhón=0)={:.4}; xa(0,35°)={:.4}; xa(0.25,0)={:.4}",
        xa(0.0, 0.0), xa(0.0, 35f64.to_radians()), xa(0.25, 0.0));
    println!("  khoảng háng-cổ chân đạt được: {:.4}..{:.4} m (dao động {:.2} mm)", mn, mx, (mx - mn) * 1e3);
}

/// Ngồi: độ nghiêng cẳng chân (độ, so đứng thẳng) theo LUI_TI_LE bằng tam giác hai đoạn (gối chìa ra trước), hông ở
/// cao_ghe + 0,2·đùi, lùi LUI·đùi sau cổ chân (xấp xỉ mặt phẳng dọc).
fn ngoi_lean(ten: &str, k: &BoKhung) {
    let g = |t: TenVrm| k.vrm_xuong(t).unwrap();
    let (u, l, f) = (g(TenVrm::LeftUpperLeg), g(TenVrm::LeftLowerLeg), g(TenVrm::LeftFoot));
    let (l1, l2) = ((k.dau(l) - k.dau(u)).length() as f64, (k.dau(f) - k.dau(l)).length() as f64);
    let cao = 0.45 + 0.2 * l1;
    let dy = cao - k.dau(f).y as f64;
    let mut out = String::new();
    for lui in [0.6, 0.7, 0.8, 0.9, 1.0] {
        let (hz, hy) = (-lui * l1, dy); // hông (z, y) so với cổ chân (0, 0)
        let d = hz.hypot(hy);
        let a = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
        let h = (l1 * l1 - a * a).max(0.0).sqrt();
        let (ux, uy) = (-hz / d, -hy / d); // hông → cổ chân
        let (kz, ky) = (hz + a * ux + h * (-uy).abs().max(uy.abs()) * if uy < 0.0 { 1.0 } else { -1.0 }, hy + a * uy + h * ux.abs());
        let lean = (kz.atan2(ky)).to_degrees(); // cổ chân (0,0) so với gối: lệch khỏi phương đứng
        out += &format!(" LUI {lui:.1}: {:+.1}°;", lean);
    }
    println!("  {ten}: độ nghiêng cẳng chân khi ngồi theo LUI:{out}");
}

/// Chân nghỉ đứng nghỉ: khoảng háng→cổ chân nếu dời chân vào trong (ngang) 0,02 − `vao`.
fn nghi_ngang(k: &BoKhung) {
    let nghi = Ben::Phai;
    let ra = DungNghi.sinh(k, &ThamSo::moi(30.0)).unwrap();
    let iu = k.vrm_xuong(theo_ben(nghi, TenVrm::LeftUpperLeg)).unwrap();
    let hang = (0..ra.cd.so_khung).map(|f| the_gioi_d(k, &ra.cd, f)[iu].w_axis.truncate()).sum::<V3>() / ra.cd.so_khung as f64;
    let mut out = String::new();
    for lat in [0.02, -0.02, -0.04, -0.06, -0.08, -0.10] {
        let mui = mui_nghi(k, nghi).unwrap() + 0.06 * TRUOC + lat * dau_ben(nghi) * TRAI;
        let d = (ban_chan_tu_mui(k, nghi, &[mui], &[0.0], &[1.0]).unwrap().co_chan[0] - hang).length();
        out += &format!(" ngang {lat:+.2}: {d:.4};");
    }
    println!("  khoảng háng-cổ chân (nhón 0) theo dời ngang:{out}");
}

fn main() {
    let that = khung_that();
    let gia = khung_gia(0, true, &[]);
    for b in [Ben::Trai] {
        hinh_hoc("KHUNG GIẢ", &gia, b);
        hinh_hoc("KHUNG THẬT", &that, b);
    }
    hinh_hoc("KHUNG THẬT", &that, Ben::Phai);
    let ds = danh_sach();
    for bs in ds.iter().filter(|b| ["dung_nghi", "chay", "ngoi", "thu_bien_do"].contains(&b.ten())) {
        for (nhan, k) in [("THẬT", &that), ("giả", &gia)] {
            let Ok(ra) = bs.sinh(k, &ThamSo::moi(30.0)) else { println!("{} {nhan}: lỗi sinh", bs.ten()); continue };
            let ten = format!("{} {nhan}", bs.ten());
            bao_vuot(&ten, k, &ra);
            if bs.ten() == "dung_nghi" { truot_chi_tiet(k, &ra); nghi_chan(k, &ra); nghi_ngang(k); }
            if bs.ten() == "ngoi" { ngoi_lean(&ten, k); }
            if bs.ten() == "chay" || bs.ten() == "ngoi" { phan_tich_gap(&ten, k, &ra); }
            let _ = (nguong_cho, ve_nguoi_que);
        }
    }
}
