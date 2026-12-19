//! Chẩn đoán cân bằng `quay_nguoi` (DONG-8.1): `cargo run -q -p xuong-dong-tac --offline --example cd_quay_nguoi_can_bang`.
//! Khung giả + khung thật (makima hạ tay 45, antonia_e), nhiều góc/tốc độ. Mỗi dòng:
//! - 1c: khung một chân chạm — ra ngoài đoạn/bao lồi điểm tì (mm), xa đường gót–mũi chân trụ (mm), lề dọc nhỏ nhất
//!   tới hai đầu đoạn (mm, âm = ra ngoài);
//! - 2c: khung hai chân — ra ngoài bao lồi (mm), lề trong nhỏ nhất (mm, khoảng cách tới cạnh bao lồi);
//! - giật thân (°/khung@30), a_max (m/s²), gai, trượt (mm), chìm (mm), số ô vượt khớp, số khung/giây, số bước.

use std::path::Path;
use xuong_dong::de_chan::diem_de;
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::kiem_chuyen_dong;
use xuong_dong::gioi_han_bang::bang_gioi_han;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::gia_toc::do_gia_toc;
use xuong_dong_do::kieu::{do_chim, do_truot, m4_sang_d, Ben, BoKhung, M4, V3};
use xuong_dong_do::than_trong_tam::{bao_loi, do_than_trong_tam, giat_than_quy_30, ngoai_bao_loi, CHAM_SAN_MM};
use xuong_dong_do::trong_tam::trong_tam_the_gioi;
use xuong_dong_do::kieu::TenVrm;
use xuong_dong_tac::kieu::ThamSo;
use xuong_dong_tac::quay_nguoi::quay_nguoi;
use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::dung::tu_newcharmorph;

fn khung_that() -> BoKhung {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("nạp tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 45.0, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

/// Lề trong (m) của p trong bao lồi ngược chiều kim đồng hồ: min khoảng cách có dấu tới các cạnh (âm = ngoài).
fn le_trong(h: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let n = h.len();
    if n < 3 {
        return f64::NAN;
    }
    (0..n)
        .map(|i| {
            let (a, b) = (h[i], h[(i + 1) % n]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            ((p[0] - a[0]) * dz * -1.0 + (p[1] - a[1]) * dx) / (dx * dx + dz * dz).sqrt().max(1e-12)
        })
        .fold(f64::INFINITY, f64::min)
}

#[derive(Default)]
struct Tk {
    n1: usize,
    ngoai1: f64,
    xa_duong: f64,
    le_doc: f64,
    n2: usize,
    ngoai2: f64,
    le2: f64,
}

/// Góc gối (°) chân `b` từ FK: 180° − góc (háng–gối–cổ chân); thẳng = 0.
fn goc_goi(k: &BoKhung, tg: &[M4], b: Ben) -> f64 {
    let p = |t: TenVrm| tg[k.vrm_xuong(xuong_dong::tra_xuong::theo_ben(b, t)).unwrap()].w_axis.truncate();
    let (h, g, c) = (p(TenVrm::LeftUpperLeg), p(TenVrm::LeftLowerLeg), p(TenVrm::LeftFoot));
    (g - h).normalize().dot((c - g).normalize()).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Gối: (gối nghỉ, gối max, gối khung 0, gối khung cuối) max hai chân; hạ hông (mm) max, khung 0, cuối; lệch xoay
/// khớp chân khung 0/cuối so nghỉ (°, max các xương chân).
fn do_goi(k: &BoKhung, cd: &xuong_dong_do::kieu::ChuyenDong) -> String {
    let nghi = the_gioi_d(k, &xuong_dong_do::kieu::ChuyenDong::nghi(k, 1, 30.0, "n"), 0);
    let ih = k.vrm_xuong(TenVrm::Hips).unwrap();
    let g = |tg: &[M4]| goc_goi(k, tg, Ben::Trai).max(goc_goi(k, tg, Ben::Phai));
    let (g0, y0) = (g(&nghi), nghi[ih].w_axis.y);
    let tgs: Vec<Vec<M4>> = (0..cd.so_khung).map(|f| the_gioi_d(k, cd, f)).collect();
    let gmax = tgs.iter().map(|t| g(t)).fold(0.0, f64::max);
    let ha = |t: &[M4]| (y0 - t[ih].w_axis.y) * 1000.0;
    let hmax = tgs.iter().map(|t| ha(t)).fold(0.0, f64::max);
    let chan = [TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, TenVrm::LeftFoot, TenVrm::RightUpperLeg, TenVrm::RightLowerLeg, TenVrm::RightFoot];
    let lech = |f: usize| chan.iter().filter_map(|&t| k.vrm_xuong(t)).map(|i| {
        let q = cd.xoay[cd.o(f, i)].as_dquat();
        xuong_dong_do::than_trong_tam::goc_giua_do(q, glam::DQuat::IDENTITY)
    }).fold(0.0, f64::max);
    let n = cd.so_khung - 1;
    if std::env::args().any(|a| a == "lech") {
        for &t in &chan {
            if let Some(i) = k.vrm_xuong(t) {
                println!("        {t:?} k0 {:.2}°", xuong_dong_do::than_trong_tam::goc_giua_do(cd.xoay[cd.o(0, i)].as_dquat(), glam::DQuat::IDENTITY));
            }
        }
        let tg0 = &tgs[0];
        println!("        hông k0 lệch {:.2?} mm", (tg0[ih].w_axis - nghi[ih].w_axis).truncate() * 1000.0);
    }
    format!("gối nghỉ {g0:.1} max {gmax:.1} k0 {:.1} cuối {:.1} | hạ max {hmax:.1} k0 {:.1} cuối {:.1} mm | lệch khớp chân k0 {:.2}° cuối {:.2}°",
            g(&tgs[0]), g(&tgs[n]), ha(&tgs[0]), ha(&tgs[n]), lech(0), lech(n))
}

fn chay(nhan: &str, k: &BoKhung, goc: f64, buoc: f64, giay: f64, fps: f64) {
    let ts = ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay);
    let ra = match quay_nguoi(k, &ts) {
        Ok(r) => r,
        Err(e) => return println!("{nhan} {goc} lỗi {e}"),
    };
    let ds: Vec<Vec<(usize, V3)>> = [Ben::Trai, Ben::Phai].iter().map(|&b| {
        let d = diem_de(k, b).unwrap();
        [Some(d.got), Some(d.de), d.dau_ngon].into_iter().flatten()
            .map(|p| (p.xuong, m4_sang_d(k.xuong[p.xuong].nghi).inverse().transform_point3(p.vi_tri))).collect()
    }).collect();
    let mut t = Tk { le_doc: f64::INFINITY, le2: f64::INFINITY, ..Default::default() };
    for f in 0..ra.cd.so_khung {
        let tg: Vec<M4> = the_gioi_d(k, &ra.cd, f);
        let tt = trong_tam_the_gioi(k, &tg);
        let p = [tt.x, tt.z];
        let mut cham: Vec<[f64; 2]> = Vec::new();
        let mut chan = Vec::new();
        for (j, d) in ds.iter().enumerate() {
            let w: Vec<V3> = d.iter().map(|(x, c)| tg[*x].transform_point3(*c)).collect();
            let c: Vec<[f64; 2]> = w.iter().filter(|q| q.y * 1000.0 <= CHAM_SAN_MM).map(|q| [q.x, q.z]).collect();
            if !c.is_empty() {
                chan.push((j, w[0], *w.last().unwrap()));
                cham.extend(c);
            }
        }
        if cham.is_empty() {
            continue;
        }
        let ngoai = ngoai_bao_loi(&cham, p) * 1000.0;
        if chan.len() == 1 {
            let (_, g, m) = chan[0];
            let (ax, az) = (m.x - g.x, m.z - g.z);
            let l = (ax * ax + az * az).sqrt();
            let (px, pz) = (tt.x - g.x, tt.z - g.z);
            let doc = (px * ax + pz * az) / l;
            t.n1 += 1;
            t.ngoai1 = t.ngoai1.max(ngoai);
            t.xa_duong = t.xa_duong.max((px * az - pz * ax).abs() / l * 1000.0);
            t.le_doc = t.le_doc.min(doc.min(l - doc) * 1000.0);
        } else {
            t.n2 += 1;
            t.ngoai2 = t.ngoai2.max(ngoai);
            t.le2 = t.le2.min(le_trong(&bao_loi(&cham), p) * 1000.0);
        }
    }
    let (xt, _) = do_than_trong_tam(k, &ra, None);
    let (a, gai) = do_gia_toc(k, &ra.cd);
    let vs = kiem_chuyen_dong(k, &ra.cd, &bang_gioi_han());
    let vuot = vs.len();
    if std::env::args().any(|a| a == "vuot") {
        for v in &vs {
            let t = k.vrm_cua(v.xuong);
            let gh = bang_gioi_han().into_iter().find(|g| Some(g.ten) == t);
            let goc = gh.as_ref().map(|g| xuong_dong::gioi_han::goc_khop(k, g, v.xuong, ra.cd.xoay[ra.cd.o(v.khung, v.xuong)].as_dquat()));
            println!("    vượt {:?} khung {} {:.2}° [xoắn, gập, dạng] {goc:.1?} biên {:?}", t, v.khung, v.do_vuot,
                     gh.map(|g| (g.xoan, g.gap, g.dang)));
        }
    }
    let m = |kh: &str| ra.cd.meta.get(kh).cloned().unwrap_or_default();
    let tgs: Vec<Vec<M4>> = (0..ra.cd.so_khung).map(|f| the_gioi_d(k, &ra.cd, f)).collect();
    let nd = xuong_dong_do::ngoai_de::trong_tam_ngoai_de(k, &ra, &tgs, &[]);
    println!("      thước 8.1: ngoài {:.2} mm ({} k), bay {} | {}", nd.vuot_max_mm, nd.so_khung_ngoai, nd.so_khung_bay, do_goi(k, &ra.cd));
    println!(
        "{nhan:5} {goc:5} b{buoc} {giay}s {fps}fps | 1c {:2}k ngoài {:5.1} xa-đường {:4.1} lề-dọc {:5.1} | 2c {:2}k ngoài {:5.1} lề {:5.1} | giật {:.3} a {:5.1} gai {:.2} trượt {:.3} chìm {:.2} vượt {vuot} | {} k {:.2}s {} bước, sai {:.2}mm",
        t.n1, t.ngoai1, t.xa_duong, t.le_doc, t.n2, t.ngoai2, t.le2, giat_than_quy_30(&xt), a, gai, do_truot(k, &ra), do_chim(k, &ra.cd),
        ra.cd.so_khung, (ra.cd.so_khung - 1) as f64 / fps, m("so_buoc"), m("sai_trong_tam_mm").parse::<f64>().unwrap_or(f64::NAN)
    );
}

fn main() {
    let that = khung_that();
    let gia = khung_gia(0, true, &[]);
    for (goc, buoc, giay, fps) in [(90.0, 3.0, 2.3, 30.0), (90.0, 3.0, 1.5, 30.0), (-90.0, 3.0, 1.5, 30.0), (180.0, 3.0, 1.5, 30.0), (90.0, 3.0, 0.8, 30.0),
                                   (90.0, 3.0, 3.0, 30.0), (45.0, 2.0, 1.0, 30.0), (-180.0, 6.0, 3.0, 60.0), (90.0, 1.0, 0.8, 24.0)] {
        chay("GIẢ", &gia, goc, buoc, giay, fps);
        chay("THẬT", &that, goc, buoc, giay, fps);
    }
}
