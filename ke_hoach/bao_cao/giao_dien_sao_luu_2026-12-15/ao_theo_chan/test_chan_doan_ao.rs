//! Chẩn đoán áo "rách/biến mất": đo khoảng cách CÓ DẤU (âm = trong thân) của đỉnh áo so mặt thân, ở 3 chỗ:
//! (1) đầu ra `mac_nghi_co_da`, (2) lưới app thật đưa lên (`KhoVaiThat::mac` + LBS nghỉ của tầng Vai) so thân app vẽ
//! (tầng GanDa), (3) lệch giữa thân truyền cho `mac_nghi` và thân đang vẽ. Không assert; `#[ignore]`.
use std::path::PathBuf;
use xuong_app::ghep::da::chuan_bi;
use xuong_app::ghep::vai_glb::DocGlbApp;
use xuong_app::ghep::vai_that::KhoVaiThat;
use xuong_app::kieu_ghep::{CachGan, KhoVai};
use xuong_kieu::kieu::{phap_tuyen, lbs_dinh, ma_tran_da, the_gioi, Mat4, TuyChonDung, Vec3};
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::kieu::{KhoDo, ThanMac};
use xuong_vai::mac_nghi::mac_nghi_co_da;
use xuong_vai::nap_kho::{doc_ket_qua, KhoThuMuc};

fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"D:\single-person-v4"))
}

/// "tổng | trong thân % | p50/p95/max độ sâu (mm, chỉ đỉnh trong) | % ngoài [0,5] | % >5 mm | % <-5 mm"
fn tom_tat(kc: &KcHop, p: &[Vec3]) -> String {
    let d: Vec<f32> = p.iter().map(|&x| kc.kc(x).0 * 1000.0).collect();
    let n = d.len().max(1) as f32;
    let pc = |f: &dyn Fn(f32) -> bool| 100.0 * d.iter().filter(|&&x| f(x)).count() as f32 / n;
    let mut sau: Vec<f32> = d.iter().filter(|&&x| x < 0.0).map(|x| -x).collect();
    sau.sort_by(f32::total_cmp);
    let q = |t: f32| sau.get(((sau.len() as f32 - 1.0) * t) as usize).copied().unwrap_or(0.0);
    let mx = sau.last().copied().unwrap_or(0.0);
    format!(
        "n={:>6} trong={:>5.1}% sâu p50/p95/max={:.1}/{:.1}/{:.1}mm  ngoài[0,5]={:.1}% >5mm={:.1}% <-5mm={:.1}%",
        d.len(), pc(&|x| x < 0.0), q(0.5), q(0.95), mx, pc(&|x| !(0.0..=5.0).contains(&x)), pc(&|x| x > 5.0), pc(&|x| x < -5.0)
    )
}

fn lech_max(a: &[Vec3], b: &[Vec3]) -> (f32, f32) {
    let mut d: Vec<f32> = a.iter().zip(b).map(|(x, y)| (*x - *y).length() * 1000.0).collect();
    d.sort_by(f32::total_cmp);
    (d.get(d.len() / 2).copied().unwrap_or(0.0), d.last().copied().unwrap_or(0.0))
}

/// % tam giác có pháp tuyến mặt quay VÀO thân (dot với pháp tuyến kc < 0) — nghi lật mặt.
fn lat_mat(kc: &KcHop, p: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut dem = 0usize;
    for t in tam {
        let (a, b, c) = (p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]);
        let n = (b - a).cross(c - a).normalize_or_zero();
        let g = (a + b + c) / 3.0;
        if n.dot(kc.kc(g).1) < 0.0 {
            dem += 1;
        }
    }
    100.0 * dem as f32 / tam.len().max(1) as f32
}

const BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];

#[test]
#[ignore = "chẩn đoán áo: cần Antonia + quan_ao thật"]
fn chan_doan_ao() {
    let goc = goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let nv = n.may_nguoi.dung_nhan_vat(&TuyChonDung::default()).expect("dựng nhân vật");
    let mut dinh_nghi = Vec::new();
    n.may_nguoi.luoi_nghi(&mut dinh_nghi);
    // Thân app VẼ = tầng GanDa: dinh_nghi → GanLbs với ma trận da của tư thế nghỉ (tầng Dong, không clip).
    let tt = nv.tu_the_nghi();
    let (mut tg, mut mtd): (Vec<Mat4>, Vec<Mat4>) = (Vec::new(), Vec::new());
    the_gioi(&nv.khung, &tt, &mut tg);
    ma_tran_da(&nv.khung, &tg, &mut mtd);
    let gan = chuan_bi(CachGan::Lbs, &nv);
    let mut ve = vec![Vec3::ZERO; nv.dinh.len()];
    gan.bo.gan(&mtd, &dinh_nghi, &mut ve);
    let (m1, mx1) = lech_max(&nv.dinh, &dinh_nghi);
    let (m2, mx2) = lech_max(&dinh_nghi, &ve);
    let (m3, mx3) = lech_max(&nv.dinh, &ve);
    println!("THÂN: nv.dinh vs dinh_nghi (thân app đưa cho Vai) lệch p50/max {m1:.2}/{mx1:.2} mm; dinh_nghi vs thân VẼ {m2:.2}/{mx2:.2} mm; nv.dinh vs VẼ {m3:.2}/{mx3:.2} mm");
    let (lo, hi) = nv.dinh.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    println!("thân hộp {lo:?}..{hi:?}, {} đỉnh, {} tam giác", nv.dinh.len(), nv.tam.len());
    let kc_than = KcHop::moi(&dinh_nghi, &nv.tam, 1e-6);
    let kc_ve = KcHop::moi(&ve, &nv.tam, 1e-6);
    for d in [0.01f32, -0.01] {
        let (mut vao, mut ra) = (0, 0);
        let mut pt = Vec::new();
        phap_tuyen(&dinh_nghi, &nv.tam, &mut pt);
        for i in (0..dinh_nghi.len()).step_by(37) {
            if kc_than.kc(dinh_nghi[i] + pt[i] * d).0 < 0.0 { vao += 1 } else { ra += 1 }
        }
        println!("SANITY dịch thân {d:+} m theo pháp tuyến: trong {vao}, ngoài {ra}");
    }
    let da_than = nv.da.as_ref().expect("da thân");
    let thu_muc = goc.join("quan_ao");
    let s = std::fs::read_to_string(thu_muc.join("_ket_qua.json")).expect("_ket_qua.json");
    let mut kho_app = KhoVaiThat::moi(goc.clone());
    for id in BO {
        let t0 = std::time::Instant::now();
        let muc = doc_ket_qua(&s).expect("json").into_iter().filter(|m| m.ten == id).collect();
        let kho = KhoThuMuc { goc: thu_muc.clone(), muc, doc: Box::new(DocGlbApp), so_bo_loai: 0 };
        let bo = kho.nap(id).expect("nạp bộ");
        let cao: Option<f32> = serde_json::from_str::<serde_json::Value>(&s).ok().and_then(|g| {
            g["bo"].as_array()?.iter().find(|o| o["bo"].as_str() == Some(id))?["cao_nguoi_m"].as_f64().map(|x| x as f32)
        });
        let tho = bo.clone();
        let than = ThanMac { dinh: &dinh_nghi, tam: &nv.tam, khung: &nv.khung, da: da_than, moc: &[] };
        let (moi, hong) = mac_nghi_co_da(bo, &than, &kc_than, cao);
        println!("\n===== {id} (cao {cao:?}, mảnh hỏng loại {:?}) {:.0}s =====", hong.iter().map(|h| &h.0).collect::<Vec<_>>(), t0.elapsed().as_secs_f32());
        let tat: Vec<Vec3> = moi.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect();
        println!("(1) đầu ra mac_nghi_co_da vs thân truyền vào : {}", tom_tat(&kc_than, &tat));
        println!("(1') cùng đỉnh vs thân VẼ                    : {}", tom_tat(&kc_ve, &tat));
        for m in &moi.manh {
            println!("   [{:?}] {:<22} {}", m.loai, m.ten, tom_tat(&kc_than, &m.dinh));
        }
        // (2) app thật.
        let l = kho_app.mac(id, &nv, &dinh_nghi, false).expect("app mặc");
        let (md, mxd) = lech_max(&tat, &l.vi_tri);
        println!("(2a) lưới KhoVaiThat::mac vs (1): lệch p50/max {md:.3}/{mxd:.3} mm (kỳ vọng 0)");
        let da = kho_app.da(id).expect("da áo");
        let mut ra = Vec::new();
        lbs_dinh(&l.vi_tri, &da, &mtd, &mut ra);
        let (ml, mxl) = lech_max(&l.vi_tri, &ra);
        println!("(2b) LBS nghỉ (mtd tư thế nghỉ) làm áo dời p50/max {ml:.2}/{mxl:.2} mm");
        println!("(2) áo ở nghỉ (sau Vai, không clip) vs thân VẼ : {}", tom_tat(&kc_ve, &l.vi_tri));
        println!("(2') áo sau LBS nghỉ vs thân VẼ               : {}", tom_tat(&kc_ve, &ra));
        let mut dau = 0usize;
        for m in &moi.manh {
            let k = m.dinh.len();
            println!("   (2) mảnh {:<22} vs VẼ: {}", m.ten, tom_tat(&kc_ve, &l.vi_tri[dau..dau + k]));
            dau += k;
        }
        for m in &moi.manh {
            let Some(g) = tho.manh.iter().find(|g| g.ten == m.ten) else { continue };
            let cl = |a: &[Vec3], t: &[[u32; 3]]| t.iter().map(|t| { let e = |i: usize, j: usize| (a[t[i] as usize] - a[t[j] as usize]).length(); e(0, 1).max(e(1, 2)).max(e(2, 0)) }).collect::<Vec<f32>>();
            let (e0, e1) = (cl(&g.dinh, &g.tam), cl(&m.dinh, &m.tam));
            let keo = e0.iter().zip(&e1).filter(|(a, b)| **b > 2.0 * **a + 0.005).count();
            println!("   (D) {:<22} tam={} giãn cạnh >2x so GLB thô: {:.1}%  lật mặt vào thân: ra {:.1}% / thô {:.1}%", m.ten, m.tam.len(), 100.0 * keo as f32 / e0.len().max(1) as f32, lat_mat(&kc_ve, &m.dinh, &m.tam), lat_mat(&kc_ve, &g.dinh, &g.tam));
        }
        println!("(C) % tam giác áo quay mặt VÀO thân: {:.1}%", lat_mat(&kc_ve, &l.vi_tri, &l.tam));
    }
}
