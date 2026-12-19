//! Chẩn đoán (`#[ignore]`, CHỈ IN SỐ, không ngưỡng): thử "căn cứng theo từng mảnh" sau căn cả bộ (2026-12-15), mô
//! phỏng NGAY TRONG TEST, không sửa src. Sau co, mỗi mảnh có các ứng viên dời: `0` (không dời, như đường cũ), `d0`
//! (dời chung cả bộ = `can_cung::can_ca_bo`), `d0+r` (r = `uoc_doi_cung` riêng mảnh sau d0; khoá y nếu mảnh chạm
//! sàn). Phương án: V0 khong (tất cả 0) | V1 chung (tất cả d0 = src hiện tại) | V2 chon (mỗi mảnh chọn 0/d0 theo
//! |kc| p50 của chính nó) | V3 rieng (chọn 0/d0/d0+r) | V4 rieng10 (như V3, |r| ≤ 10 cm). Luật chỉ dùng hình học.
//! Mỗi phương án: p50/p95 từng mảnh trước mặc và sau phần còn lại của `mac_nghi` (phân loại → giày → lọc → vừa
//! dáng tu_the), rồi V2, V3 chạy 6 tư thế (`chung_xg::chay_bo`) ra số kiểu `ba_bo`. Ghi `_thu/vai/lech_ao/can_cum.csv`.
//! Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test chan_doan_can_cum -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;
mod chung_xg;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use chung_xg::{chay_bo, ngan, phan_vi};
use std::fmt::Write as _;
use xuong_vai::can_cung::{can_ca_bo, SAN_CHAM};
use xuong_vai::can_giay::can_giay;
use xuong_vai::kiem_dau_vao::loc_manh_hong;
use xuong_vai::kieu::{BoDo, ThanMac, TruongKc, Vec3};
use xuong_vai::lech_cung::uoc_doi_cung;
use xuong_vai::mac_nghi::mac_nghi;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

const BA_BO: [&str; 3] = ["vay_xanh_mu", "do_chien", "bo_cong_so"];
const PA: [&str; 5] = ["V0_khong", "V1_chung", "V2_chon", "V3_rieng", "V4_rieng10"];

/// Phần còn lại của `mac_nghi` sau bước căn (giống src: phân loại → giày → lọc tỉ lệ 1 → vừa dáng tu_the).
fn mac_tiep(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc) -> BoDo {
    phan_loai_bo(&mut bo, than, kc, &[]);
    can_giay(&mut bo, than.dinh);
    let (bo, _) = loc_manh_hong(&bo, kc, 1.0);
    vua_dang_do(&bo, than, kc, &ThamSoVua { tu_the: true, ..Default::default() }).0
}

/// Số cụm mảnh theo hộp bao chồng nhau (nới 1 cm) — để xem "cụm" có tách được không.
fn so_cum(bo: &BoDo) -> usize {
    let h: Vec<(Vec3, Vec3)> = bo.manh.iter().map(|m| m.dinh.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, p| (a.0.min(*p), a.1.max(*p)))).collect();
    let mut cha: Vec<usize> = (0..h.len()).collect();
    fn g(c: &mut [usize], mut i: usize) -> usize { while c[i] != i { i = c[i]; } i }
    for i in 0..h.len() {
        for j in i + 1..h.len() {
            if (h[i].0 - Vec3::splat(0.01)).cmple(h[j].1).all() && (h[j].0 - Vec3::splat(0.01)).cmple(h[i].1).all() {
                let (a, b) = (g(&mut cha, i), g(&mut cha, j));
                cha[a.max(b)] = a.min(b);
            }
        }
    }
    (0..h.len()).filter(|&i| g(&mut cha, i) == i).count()
}

/// Ứng viên dời của mỗi mảnh (bộ đã co): (0, d0, d0+r?) kèm p50 mm từng ứng viên.
fn ung_vien(co: &BoDo, d0: Vec3, san: f32, kc: &dyn TruongKc) -> Vec<Vec<(Vec3, f32)>> {
    co.manh.iter().map(|m| {
        let p50 = |t: Vec3| phan_vi(&m.dinh.iter().map(|p| *p + t).collect::<Vec<_>>(), kc).0;
        let mut v = vec![(Vec3::ZERO, p50(Vec3::ZERO)), (d0, p50(d0))];
        let sau: Vec<Vec3> = m.dinh.iter().map(|p| *p + d0).collect();
        if let Some(r) = uoc_doi_cung(&sau, 1.0, kc) {
            let mut r = r.doi;
            if sau.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - san < SAN_CHAM {
                r.y = 0.0;
            }
            v.push((d0 + r, p50(d0 + r)));
        }
        v
    }).collect()
}

/// Chọn ứng viên theo phương án `pa` (chỉ số trong `PA`).
fn chon(uv: &[(Vec3, f32)], pa: usize, d0: Vec3) -> usize {
    let tot = |ds: &[usize]| *ds.iter().filter(|&&k| k < uv.len()).min_by(|&&a, &&b| uv[a].1.total_cmp(&uv[b].1)).unwrap_or(&1);
    match pa {
        0 => 0,
        1 => 1,
        2 => tot(&[1, 0]),
        3 => tot(&[1, 0, 2]),
        _ => tot(&if uv.len() > 2 && (uv[2].0 - d0).length() <= 0.10 { vec![1, 0, 2] } else { vec![1, 0] }),
    }
}

#[test]
#[ignore = "chẩn đoán xuyên/giãn sau căn cứng"]
fn chan_doan_can_cum() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kc = &t.kc;
    let san = than.dinh.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let kho = KhoThat::mo();
    let mut csv = String::from("bo,phuong_an,manh,chon,doi_x_cm,doi_y_cm,doi_z_cm,p50_truoc_mm,p95_truoc_mm,loai_sau,p50_sau_mm,p95_sau_mm\n");
    for b in BA_BO {
        let (mut bo, cao) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        let s = ti_le_cao(&than, cao);
        let mut co = bo.clone();
        co.manh.iter_mut().flat_map(|m| m.dinh.iter_mut()).for_each(|p| *p *= s);
        let d0 = { let mut x = bo.clone(); can_ca_bo(&mut x, s, san, kc).doi };
        let uv = ung_vien(&co, d0, san, kc);
        println!("\n== {b}: d0 ({:.1}, {:.1}, {:.1}) cm, {} mảnh, {} cụm hộp chồng", d0.x * 100.0, d0.y * 100.0, d0.z * 100.0, co.manh.len(), so_cum(&co));
        for (m, u) in co.manh.iter().zip(&uv) {
            let r = u.get(2).map_or(String::from("-"), |x| format!("d0+r ({:.1},{:.1},{:.1}) {:.1}", x.0.x * 100.0, x.0.y * 100.0, x.0.z * 100.0, x.1));
            println!("  ỨNG VIÊN {:<11} n={:<5} p50: 0 → {:.1} | d0 → {:.1} | {r}", ngan(&m.ten), m.dinh.len(), u[0].1, u[1].1);
        }
        for (pa, ten_pa) in PA.iter().enumerate() {
            let mut v = co.clone();
            let mut ky = Vec::new();
            for (m, u) in v.manh.iter_mut().zip(&uv) {
                let k = chon(u, pa, d0);
                m.dinh.iter_mut().for_each(|p| *p += u[k].0);
                ky.push((k, u[k].0));
            }
            let truoc: Vec<(f32, f32)> = v.manh.iter().map(|m| { let p = phan_vi(&m.dinh, kc); (p.0, p.1) }).collect();
            let tong0 = phan_vi(&v.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect::<Vec<_>>(), kc);
            let sau = mac_tiep(v.clone(), &than, kc);
            let tong1 = phan_vi(&sau.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect::<Vec<_>>(), kc);
            println!(" {ten_pa}: TONG trước mặc {:.1}/{:.1} → sau mặc {:.1}/{:.1} mm; Om/Rong/Cung {}", tong0.0, tong0.1, tong1.0, tong1.1,
                ["om", "rong", "cung"].map(|l| sau.manh.iter().filter(|m| m.loai.ten() == l).count().to_string()).join("/"));
            for ((m, (k, d)), (p50, p95)) in v.manh.iter().zip(&ky).zip(&truoc) {
                let ms = sau.manh.iter().find(|x| x.ten == m.ten);
                let (l, q) = ms.map_or(("-", (f32::NAN, f32::NAN)), |x| { let p = phan_vi(&x.dinh, kc); (x.loai.ten(), (p.0, p.1)) });
                println!("    {:<11} chọn {k} ({:.1},{:.1},{:.1}) cm: {p50:.1}/{p95:.1} → {l} {:.1}/{:.1}", ngan(&m.ten), d.x * 100.0, d.y * 100.0, d.z * 100.0, q.0, q.1);
                let _ = writeln!(csv, "{b},{ten_pa},{},{k},{:.2},{:.2},{:.2},{p50:.1},{p95:.1},{l},{:.1},{:.1}", ngan(&m.ten), d.x * 100.0, d.y * 100.0, d.z * 100.0, q.0, q.1);
            }
            let _ = writeln!(csv, "{b},{ten_pa},TONG,-,,,,{:.1},{:.1},-,{:.1},{:.1}", tong0.0, tong0.1, tong1.0, tong1.1);
            if pa == 2 || pa == 3 {
                tu_the(&t, &than, &sau, ten_pa);
            }
        }
        // Cột "src hiện tại": gọi thẳng `mac_nghi` (không qua mô phỏng trong test) — phải trùng V2_chon.
        let (sau, _) = mac_nghi(bo.clone(), &than, kc, cao);
        let tong = phan_vi(&sau.manh.iter().flat_map(|m| m.dinh.iter().copied()).collect::<Vec<_>>(), kc);
        println!(" SRC_HIEN_TAI: TONG sau mặc {:.1}/{:.1} mm", tong.0, tong.1);
        for m in &sau.manh {
            let p = phan_vi(&m.dinh, kc);
            println!("    {:<11} src {} {:.1}/{:.1}", ngan(&m.ten), m.loai.ten(), p.0, p.1);
            let _ = writeln!(csv, "{b},SRC_HIEN_TAI,{},-,,,,,,{},{:.1},{:.1}", ngan(&m.ten), m.loai.ten(), p.0, p.1);
        }
        let _ = writeln!(csv, "{b},SRC_HIEN_TAI,TONG,-,,,,,,-,{:.1},{:.1}", tong.0, tong.1);
    }
    let ra = chung_that::thu_muc_ra().join("lech_ao");
    std::fs::create_dir_all(&ra).expect("tạo lech_ao");
    std::fs::write(ra.join("can_cum.csv"), csv).expect("ghi can_cum.csv");
}

/// Chạy 6 tư thế cho bộ đã mặc, in số kiểu `ba_bo` (max qua tư thế của tổng đỉnh xuyên, xuyên max, giãn max) + từng mảnh.
fn tu_the(t: &chung_that::bo::ThanThat, than: &ThanMac, bo: &BoDo, pa: &str) {
    let kq = chay_bo(t, than, bo);
    let (mut x, mut mm, mut g) = (0u32, 0f32, 0f32);
    for tt in kq.iter().filter(|k| k.ten != "nghi") {
        x = x.max(tt.manh.iter().map(|k| k.so.dinh_xuyen).sum());
        for k in &tt.manh {
            (mm, g) = (mm.max(k.so.xuyen_max_mm), g.max(k.so.gian));
            if k.so.dinh_xuyen > 0 || k.so.gian > 0.05 {
                println!("      {pa} {:<15} {:<11} {:<4} xuyên {} max {:.2} mm giãn {:.1} %", tt.ten, ngan(&k.ten), k.loai.ten(), k.so.dinh_xuyen, k.so.xuyen_max_mm, k.so.gian * 100.0);
            }
        }
    }
    println!("   BA_BO {pa} [{}]: xuyên {x} đỉnh, max {mm:.2} mm, giãn {:.1} %", bo.ten, g * 100.0);
}
