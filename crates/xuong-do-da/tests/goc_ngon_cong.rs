//! DA đợt 14 — đo ứng viên thang gốc 4 ngón (`xuong_phu::ngon::goc4::CauHinhGoc4::DE_XUAT_GOC`) trên TOÀN cổng (67 ô P + N,
//! nền v6, LBS, k = 6, mặc định mới `them_mac_dinh`), không đổi ngưỡng/cách chấm. Dòng: `GOC_GON` (nền), ứng viên,
//! `DE_XUAT_CAI`, ứng viên + `DE_XUAT_CAI` (+ `G4_QUET` như `goc_ngon_cd`). In: P/67, nắm /30, N/67 + toàn cục; bảng 18 ô ×
//! chỉ số có ngưỡng P (12 ô tay + 6 ô khác); so nền: ô đạt→trượt (phải 0), (ô, chỉ số) tệ > 5 %; tư thế nắm tay CŨ
//! (`voi_nam_tay_cu`, cổng P); 12 ô ở "chỉ 4 ngón" và gập riêng từng ngón. Mỗi số chốt một dòng `DO`.
//! Chạy: `cargo test -p xuong-do-da --release --test goc_ngon_cong -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "goc_ngon_cd/bang.rs"]
mod bang;
#[path = "moc_tham_chieu/bang.rs"]
mod bang18;
#[path = "ngon4_cong/chan.rs"]
mod chan;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_cd/pose.rs"]
mod pose;
#[path = "ngon_cai_cong/so.rs"]
mod so;
#[path = "ngon4_cong/thu.rs"]
mod thu;
#[path = "goc_ngon_cd/uv.rs"]
mod uv;

use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_kieu::kieu::NhanVat;
use xuong_phu::ngon::goc4::{them_vao, CauHinhGoc4};
use xuong_phu::ngon_cai::CauHinhNgonCai;

fn dong(nvp: &NhanVat) -> Vec<(String, NhanVat)> {
    let nen = CauHinhGoc4 { co_so: CauHinhGoc4::NEN, ..Default::default() };
    let cai = CauHinhGoc4 { co_so: CauHinhNgonCai::DE_XUAT_CAI, ..Default::default() };
    let mut ds = vec![("GOC_GON".to_string(), nen), ("DE_XUAT_CAI".to_string(), cai)];
    ds.extend(uv::ds());
    ds.into_iter().map(|(t, ch)| (t, them_vao(nvp, &ch).unwrap())).collect()
}

fn so_sanh(ten: &str, moc: &[KetQuaCong], uv: &[KetQuaCong]) -> usize {
    let mut mat_tong = 0;
    for (c, cap) in ["P", "N"].iter().enumerate().take(moc.len().min(uv.len())) {
        let (mat, duoc, te) = so::so(&moc[c], &uv[c]);
        println!("--- {ten} cổng {cap}: đạt→trượt {mat}, trượt→đạt {duoc}, (ô, chỉ số) tệ > 5 %: {}", te.len());
        println!("DO {ten}_{cap}_dat_truot={mat}");
        println!("DO {ten}_{cap}_te5={}", te.len());
        te.iter().for_each(|s| println!("    {s}"));
        mat_tong += mat;
    }
    mat_tong
}

fn tom(ten: &str, p: &KetQuaCong, n: &KetQuaCong) {
    println!("[{ten}] P {}/67 · nắm {}/30 · N {}/67 · lệch T/P {:.3} mm · |V thân−1| {:.5} · chung P {:?} N {:?}",
             so::dat(p, None), so::dat(p, Some("nam_tay")), so::dat(n, None), p.lech_trai_phai_mm, p.the_tich_than,
             p.chung.truot, n.chung.truot);
    println!("DO {ten}_P={}", so::dat(p, None));
    println!("DO {ten}_nam={}", so::dat(p, Some("nam_tay")));
    println!("DO {ten}_N={}", so::dat(n, None));
}

#[test]
#[ignore = "nặng (vài phút): --release -- --ignored --nocapture --test-threads=1"]
fn goc_ngon_cong() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let ds = dong(&nvp);
    let kq: Vec<[KetQuaCong; 2]> = ds.iter().map(|(t, nv)| {
        let r = [so::chay(nv, CapCong::P), so::chay(nv, CapCong::N)];
        tom(t, &r[0], &r[1]);
        r
    }).collect();
    let d18: Vec<bang18::Dong> = ds.iter().zip(&kq)
        .map(|((t, nv), r)| bang18::Dong { ma: t.clone(), mo_ta: String::new(), kq: r[0].clone(), khung: nv.khung.clone() }).collect();
    println!("\n## Bảng 18 ô × chỉ số có ngưỡng P (`*` = trượt)\n{}", bang18::bang_18(&d18));
    let mut mat = 0;
    for i in 2..ds.len() {
        let moc = if ds[i].0.starts_with("+cai") || ds[i].0.ends_with(",1") { 1 } else { 0 };
        mat += so_sanh(&format!("{} so {}", ds[i].0, ds[moc].0), &kq[moc], &kq[i]);
    }
    println!("DO goc_ngon_cong_dat_truot={mat}");
    // tư thế nắm tay CŨ (cổng P)
    xuong_do_da::tu_the_chuan::voi_nam_tay_cu(|| {
        let p: Vec<KetQuaCong> = ds.iter().map(|(_, nv)| so::chay(nv, CapCong::P)).collect();
        for ((t, _), k) in ds.iter().zip(&p) {
            println!("[cũ {t}] P {}/67 · nắm {}/30", so::dat(k, None), so::dat(k, Some("nam_tay")));
            println!("DO cu_{t}_P={}", so::dat(k, None));
            println!("DO cu_{t}_nam={}", so::dat(k, Some("nam_tay")));
        }
        for i in 2..ds.len() {
            let moc = if ds[i].0.starts_with("+cai") || ds[i].0.ends_with(",1") { 1 } else { 0 };
            so_sanh(&format!("CŨ {} so {}", ds[i].0, ds[moc].0), &p[moc..=moc], &p[i..=i]);
        }
    });
    // dáng phụ: chỉ 4 ngón, gập riêng từng ngón
    let ca: Vec<(String, ctx::Ca)> = ds.iter().filter(|(t, _)| ["GOC_GON", "DE_XUAT_GOC", "+cai", "DE_XUAT_CAI"].contains(&t.as_str()))
        .map(|(t, nv)| (t.clone(), uv::ca(nv))).collect();
    uv::dang_phu(&ca);
}
