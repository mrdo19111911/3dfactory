//! Chẩn đoán mảnh ÔM (VAI-3.5/3.6, `#[ignore]`): mỗi mảnh ôm của `do_chien`, `bo_cong_so` (vay_xanh_mu không có mảnh
//! ôm) × 6 tư thế, giới hạn giãn TẮT rồi BẬT (cùng hàm sản phẩm `BamOm::khung`, chỉ khác `vong`). In vượt thân p99/max
//! (thước `ba_bo`), ms/khung, số vòng giới hạn, và các số đo ĐỘC LẬP với thước mà thuật toán bám theo:
//! (a) đổi góc nhị diện giữa tam giác kề so với nghỉ (p99, max, số cạnh đổi > 90°); (b) tam giác suy biến (diện tích
//! < 10 % lúc nghỉ) và lật (pháp tuyến ngược với kết quả chỉ-bám cùng khung); (c) p1 tỉ số dài cạnh / l0 (vải bị vò
//! ngắn); (d) |kc| đỉnh áo tới da tư thế p50/p99/max (mm). Ghi `xuong/_thu/vai/om_doc_lap.csv`. Không ngưỡng.
//! Chạy: `cargo test --release --offline -p xuong-vai --test vua_goc -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::buoc::buoc_om;
use chung_that::kho::KhoThat;
use chung_that::om::{OmChay, OmGoc};
use chung_that::thu_muc_ra;
use chung_that::tu_the::than_va_ma_tran;
use chung_vua::mac;
use std::fmt::Write as _;
use xuong_va_cham::kc_hop::KcHop;
use xuong_vai::gian_vuot::{do_canh, tong_hop, ThamSoVuot};
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::kieu::{LoaiManh, Manh, TruongKc, Vec3};
use xuong_vai::om_gioi_han::ThamSoGioiHan;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

const BO: [&str; 2] = ["do_chien", "bo_cong_so"];

fn pv(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    v[((v.len() - 1) as f32 * q).round() as usize]
}

fn phap(d: &[Vec3], t: [u32; 3]) -> Vec3 {
    let [a, b, c] = t.map(|i| d[i as usize]);
    (b - a).cross(c - a)
}

/// Cặp tam giác kề qua cạnh trong (cạnh có đúng 2 tam giác), thứ tự cố định.
fn cap_ke(tam: &[[u32; 3]]) -> Vec<(usize, usize)> {
    let mut e: Vec<(u32, u32, usize)> = tam.iter().enumerate().flat_map(|(i, t)| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]), i))).collect();
    e.sort_unstable();
    let mut ra = Vec::new();
    let mut i = 0;
    while i < e.len() {
        let mut j = i;
        while j < e.len() && (e[j].0, e[j].1) == (e[i].0, e[i].1) {
            j += 1;
        }
        if j - i == 2 {
            ra.push((e[i].2, e[i + 1].2));
        }
        i = j;
    }
    ra
}

/// (a) đổi nhị diện p99/max (độ), số > 90°; (b) suy biến, lật; (c) p1 tỉ số cạnh; (d) |kc| p50/p99/max mm.
fn doc_lap(m: &Manh, sau: &[Vec3], chi_bam: &[Vec3], kc: &dyn TruongKc) -> [f32; 9] {
    let goc = |d: &[Vec3], (a, b): (usize, usize)| {
        let (n1, n2) = (phap(d, m.tam[a]), phap(d, m.tam[b]));
        n1.angle_between(n2).to_degrees()
    };
    let mut nd: Vec<f32> = cap_ke(&m.tam).into_iter().map(|c| (goc(sau, c) - goc(&m.dinh, c)).abs()).filter(|x| x.is_finite()).collect();
    let gap = nd.iter().filter(|&&x| x > 90.0).count() as f32;
    let (mut suy, mut lat) = (0.0f32, 0.0f32);
    for &t in &m.tam {
        let (a0, a1) = (phap(&m.dinh, t).length(), phap(sau, t).length());
        suy += (a1 < 0.1 * a0) as u32 as f32;
        lat += (phap(sau, t).dot(phap(chi_bam, t)) < 0.0) as u32 as f32;
    }
    let mut ti: Vec<f32> = m.tam.iter().flat_map(|t| (0..3).map(move |k| (t[k] as usize, t[(k + 1) % 3] as usize)))
        .filter(|(a, b)| m.dinh[*a].distance(m.dinh[*b]) >= 1e-3).map(|(a, b)| sau[a].distance(sau[b]) / m.dinh[a].distance(m.dinh[b])).collect();
    let mut k: Vec<f32> = sau.iter().map(|&p| kc.kc(p).0.abs() * 1e3).collect();
    [pv(&mut nd, 0.99), pv(&mut nd, 1.0), gap, suy, lat, pv(&mut ti, 0.01), pv(&mut k, 0.5), pv(&mut k, 0.99), pv(&mut k, 1.0)]
}

#[test]
#[ignore = "chẩn đoán GLB thật: --release -- --ignored --nocapture"]
fn vua_goc_vuot_than() {
    let Some(t) = chung_that::than_hoac_bo_qua() else { return };
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    let ts = ThamSoVuot { l0_toi_thieu: 1e-3, ..Default::default() };
    let mut csv = String::from("bo,manh,tu_the,gioi_han,vuot_p99_pct,vuot_max_pct,ms_khung,vong,nhi_dien_p99_do,nhi_dien_max_do,canh_gap_90,tam_suy_bien,tam_lat,ti_canh_p1,kc_p50_mm,kc_p99_mm,kc_max_mm\n");
    for ten in BO {
        let (mut bo, cao) = kho.nap(ten).expect("nạp bộ");
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let (bo, _) = loc_manh_hong(&bo, &t.kc, ti_le_cao(&than, cao));
        let (moi, _) = vua_dang_do(&bo, &than, &t.kc, &ThamSoVua { cao_nguon: cao, ..Default::default() });
        let om: Vec<&Manh> = moi.manh.iter().filter(|m| m.loai == LoaiManh::Om).collect();
        for (bat, tg) in [("tat", ThamSoGioiHan { vong: 0, ..Default::default() }), ("bat", ThamSoGioiHan { bat: true, ..Default::default() })] {
            let goc: Vec<OmGoc> = om.iter().map(|m| OmGoc::moi_ts(m, &than, tg)).collect();
            for (tten, den) in &t.tu_the {
                let mut oc: Vec<OmChay> = goc.iter().map(|g| OmChay::moi(g, &than)).collect();
                buoc_om(&t, &mut t.tk.clone(), &mut oc, den);
                let (mut fin, mut mt) = (Vec::new(), Vec::new());
                than_va_ma_tran(&t.nv, den, &mut fin, &mut mt);
                let kch = KcHop::moi(&fin, &t.nv.tam, 1e-6);
                for o in &oc {
                    let g = o.g;
                    let (c, ng, kt) = do_canh(&g.than_nghi, &fin, &g.m.dinh, &o.dinh, &g.m.tam, &ts);
                    let a = tong_hop(&c, ng, kt);
                    let (mut cb, mut pt) = (Vec::new(), Vec::new());
                    g.bo.bam.dung(&g.m.dinh, &mt, &fin, &t.nv.tam, &mut pt, &mut cb);
                    let d = doc_lap(g.m, &o.dinh, &cb, &kch);
                    let ms = o.ms / o.khung.max(1) as f64;
                    let ten_m = g.m.ten.split('|').nth(1).unwrap_or(g.m.ten.as_str());
                    println!("{ten:>10} {ten_m:<20} {tten:>14} {bat}: vượt p99 {:.1}% max {:.0}% | {ms:.1} ms/khung vòng {} | nhị diện p99 {:.0}° max {:.0}° gập>90 {} | suy biến {} lật {} | cạnh p1 {:.2} | kc p50 {:.1} p99 {:.1} max {:.1} mm",
                        a.vuot_p99 * 100.0, a.vuot_max * 100.0, o.so.vong, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8]);
                    let _ = writeln!(csv, "{ten},{ten_m},{tten},{bat},{:.3},{:.3},{ms:.3},{},{:.2},{:.2},{},{},{},{:.4},{:.2},{:.2},{:.2}", a.vuot_p99 * 100.0, a.vuot_max * 100.0,
                        o.so.vong, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7], d[8]);
                }
            }
        }
    }
    std::fs::write(thu_muc_ra().join("om_doc_lap.csv"), csv).expect("ghi om_doc_lap.csv");
}
