//! Thử nghiệm "cân bằng lặp trên tư thế khó" (xuong-phu `can_lap`, tuỳ chọn, mặc định tắt) trên 3 dáng.
//! Đo trên xương phụ cấu hình V1 (`CauHinhPhu::V1`) + cổng `CauHinhCong::v1()` (nền v4) như lúc thử (DA-5.1 nhóm B);
//! mặc định mới (#14, DA-5.2) không đổi kết luận "không nhận".
//! (1) `a_soi_luoi_nghi`: tam giác lật còn lại ở gối 120° / vai 150° nằm ở / kề tam giác hỏng LÚC NGHỈ (đảo so với
//!     Antonia, hoặc cặp tự cắt thêm so với Antonia) hay ở da lành; so LBS thuần (tắt xương phụ).
//! (2) `b_cong_tat_bat`: cổng `chay_cong_k` (k = 6) tắt / bật tuỳ chọn trên 3 dáng: lật gối 120 / vai 150, ô N, ô P.
//! Chạy: `cargo test -p xuong-do-da --release --test can_lap_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[allow(dead_code)]
#[path = "ba_dang/bang.rs"]
mod bang;
#[allow(dead_code)]
#[path = "ba_dang/dang.rs"]
mod dang;

use std::collections::HashSet;

use bang::{dung_bang, truot_them, BangDang, COT};
use chung_cong::{lbs, vrm_cua_ten};
use dang::{nap, Dang, CUC_TRI_1, CUC_TRI_2, MAC_DINH};
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::{CapCong, KetQuaCong};
use xuong_do_da::tu_the_chuan::TEN_17;
use xuong_phu::can_lap::CauHinhLap;
use xuong_phu::cau_hinh::{them_theo_lap, CauHinhPhu};
use xuong_do_da::lat::{mat_na_lat, phap_mat_f64, sang_f64};
use xuong_do_da::nen_o::NEN_K;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_do_da::xuyen::cap_tu_xuyen_f64;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::kieu::XuongPhu;

const TT_KHO: [&str; 2] = ["goi_120", "vai_150"];

/// Theo từng vùng của tư thế `tt`: (tên VRM, chỉ số toàn cục các tam giác lật trong nhóm đếm của cổng).
fn lat_o(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], tt: &str) -> Vec<(String, Vec<usize>)> {
    let nvk = cat_nhan_vat(nv, NEN_K);
    let gan = lbs(&nvk);
    let t = bo_17(&nvk).expect("17 tư thế").into_iter().find(|t| t.ten == tt).expect("tư thế");
    let (dinh, _, mtd) = gan_tu_the(&nvk, gan.as_ref(), phu, &t).expect("gắn da");
    let mn = mat_na_lat(&nvk, &mtd, &dinh, &nvk.tam);
    t.vung.iter().map(|v| {
        let nhom: HashSet<[u32; 3]> = chuan_bi_vung(&nvk, v).tam_nhom.into_iter().collect();
        let ds = (0..nvk.tam.len()).filter(|&f| mn[f] && nhom.contains(&nvk.tam[f])).collect();
        (vrm_cua_ten(&nvk.khung, &nvk.khung.xuong[v.xuong].ten), ds)
    }).collect()
}

/// Tam giác hỏng lúc nghỉ của `nv` so với `goc` (cùng topology): (đảo pháp tuyến, thuộc cặp tự cắt THÊM).
fn hong_nghi(nv: &NhanVat, goc: &NhanVat) -> (Vec<bool>, Vec<bool>) {
    let (a, b) = (phap_mat_f64(&sang_f64(&nv.dinh), &nv.tam), phap_mat_f64(&sang_f64(&goc.dinh), &goc.tam));
    let dao = a.iter().zip(&b).map(|(x, y)| x.dot(*y) < 0.0).collect();
    let cap_goc: HashSet<(u32, u32)> = cap_tu_xuyen_f64(&sang_f64(&goc.dinh), &goc.tam).into_iter().collect();
    let mut cat = vec![false; nv.tam.len()];
    for (i, j) in cap_tu_xuyen_f64(&sang_f64(&nv.dinh), &nv.tam) {
        if !cap_goc.contains(&(i, j)) {
            cat[i as usize] = true;
            cat[j as usize] = true;
        }
    }
    (dao, cat)
}

/// Vòng kề theo đỉnh: vong[f] = 0 nếu f hỏng, 1/2 nếu chung đỉnh với vòng trước, u8::MAX nếu xa hơn.
fn vong_ke(nv: &NhanVat, hong: &[bool]) -> Vec<u8> {
    let mut vong: Vec<u8> = hong.iter().map(|&h| if h { 0 } else { u8::MAX }).collect();
    for k in 1..=2u8 {
        let mut dinh = vec![false; nv.dinh.len()];
        for (_, t) in nv.tam.iter().enumerate().filter(|(f, _)| vong[*f] < k) {
            t.iter().for_each(|&i| dinh[i as usize] = true);
        }
        for (f, t) in nv.tam.iter().enumerate() {
            if vong[f] == u8::MAX && t.iter().any(|&i| dinh[i as usize]) {
                vong[f] = k;
            }
        }
    }
    vong
}

/// "tổng · ở hỏng · kề 1 · kề 2 · lành" của một danh sách tam giác lật.
fn phan_loai(ds: &[usize], vong: &[u8]) -> [usize; 5] {
    let d = |k: u8| ds.iter().filter(|&&f| vong[f] == k).count();
    [ds.len(), d(0), d(1), d(2), d(u8::MAX)]
}

fn soi_dang(d: &Dang, goc: &NhanVat) {
    let nv = nap(d).expect("dáng");
    let (dao, cat) = hong_nghi(&nv, goc);
    let hong: Vec<bool> = dao.iter().zip(&cat).map(|(a, b)| *a || *b).collect();
    let vong = vong_ke(&nv, &hong);
    println!("\n## {} — hỏng lúc nghỉ: {} đảo, {} tam giác trong cặp cắt thêm", d.ma,
             dao.iter().filter(|&&x| x).count(), cat.iter().filter(|&&x| x).count());
    let phu = xuong_phu::chuoi::mac_dinh();
    let nvp = xuong_phu::chuoi::them_chuoi(&nv, &phu).expect("xương phụ");
    println!("| tư thế | vùng | xương phụ | lật | ở hỏng | kề 1 | kề 2 | lành | tam hỏng trong nhóm |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for tt in TT_KHO {
        let nhom_hong = |nvx: &NhanVat, vrm: &str| -> usize {
            let nvk = cat_nhan_vat(nvx, NEN_K);
            let t = bo_17(&nvk).unwrap().into_iter().find(|t| t.ten == tt).unwrap();
            let v = t.vung.iter().find(|v| vrm_cua_ten(&nvk.khung, &nvk.khung.xuong[v.xuong].ten) == vrm).unwrap();
            let nhom: HashSet<[u32; 3]> = chuan_bi_vung(&nvk, v).tam_nhom.into_iter().collect();
            (0..nvk.tam.len()).filter(|&f| hong[f] && nhom.contains(&nvk.tam[f])).count()
        };
        for (ten, nvx, p) in [("tắt", &nv, &[][..]), ("bật", &nvp, &phu[..])] {
            for (vrm, ds) in lat_o(nvx, p, tt) {
                let c = phan_loai(&ds, &vong);
                println!("| {tt} | {vrm} | {ten} | {} | {} | {} | {} | {} | {} |", c[0], c[1], c[2], c[3], c[4],
                         nhom_hong(nvx, &vrm));
            }
        }
    }
}

/// Cấu hình bật: mặc định `CauHinhLap::bat()`; env `CAN_LAP=phi,tran_boi` để dò tay (không đổi mặc định).
fn lap_bat() -> CauHinhLap {
    let mut c = CauHinhLap::bat();
    if let Ok(s) = std::env::var("CAN_LAP") {
        let v: Vec<f64> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        c.phi_tu_do = v.first().copied().unwrap_or(c.phi_tu_do);
        c.tran_boi = v.get(1).copied().unwrap_or(c.tran_boi);
    }
    c
}

/// Σ lật trên các vùng của tư thế `tt`.
fn lat_tong(kq: &KetQuaCong, tt: &str) -> u32 {
    kq.o.iter().filter(|o| o.tu_the == tt).map(|o| o.chi_so.lat).sum()
}

/// Cổng N (k = 6) của `nv` với xương phụ theo `lap`; trả bảng + Σ lật gối 120 / vai 150.
fn cong_lap(d: &Dang, nv: &NhanVat, lap: &CauHinhLap) -> (BangDang, [u32; 2]) {
    let nvp = them_theo_lap(nv, &CauHinhPhu::V1, lap).expect("xương phụ");
    let phu = xuong_phu::chuoi::mac_dinh();
    let kq = chay_cong_k(&nvp, &lbs, &phu, CapCong::N, &CauHinhCong::v1());
    (dung_bang(d.mo_ta, &nvp, &kq), [lat_tong(&kq, "goi_120"), lat_tong(&kq, "vai_150")])
}

/// Ô (tư thế, chỉ số) có giá trị đổi giữa `a` và `b`.
fn o_doi(a: &BangDang, b: &BangDang) -> Vec<String> {
    let mut l = Vec::new();
    for (i, t) in TEN_17.iter().enumerate() {
        for (j, ten) in COT.iter().enumerate() {
            let (x, y) = (a.hang[i][j].gia_tri, b.hang[i][j].gia_tri);
            if x != y && !(x.is_nan() && y.is_nan()) {
                l.push(format!("{t} {ten}: {x:.4} → {y:.4}"));
            }
        }
    }
    l
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn b_cong_tat_bat() {
    let lap = lap_bat();
    println!("cấu hình bật: {lap:?}\n| dáng | lật gối120 (bảng/Σ) | lật vai150 (bảng/Σ) | ô N | ô P | lệch T/P mm | V thân | cắt k |");
    println!("|---|---|---|---|---|---|---|---|");
    let mut ghi = Vec::new();
    for d in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&d).expect("dáng");
        let mut bb = Vec::new();
        for (ten, l) in [("tắt", CauHinhLap::default()), ("bật", lap)] {
            let (b, s) = cong_lap(&d, &nv, &l);
            let (n, p, _) = b.dem();
            let (g, v) = (TEN_17.iter().position(|t| *t == "goi_120").unwrap(), TEN_17.iter().position(|t| *t == "vai_150").unwrap());
            println!("| {} {ten} | {}/{} | {}/{} | {n} | {p} | {:.3} | {:.4} | {:?} |", d.ma, b.hang[g][2].gia_tri, s[0],
                     b.hang[v][2].gia_tri, s[1], b.lech_tp_mm, b.the_tich_than, b.cat_k);
            bb.push(b);
        }
        let nvp = them_theo_lap(&nv, &CauHinhPhu::V1, &CauHinhLap::default()).unwrap();
        for g in xuong_phu::kieu::GhiPhu::doc_tu(&nvp).unwrap().iter().filter(|g| g.loai != "xoan") {
            let mut m = [g.clone()];
            let d = xuong_phu::can_lap::can_lap(&nvp, &mut m, &lap, CauHinhPhu::V1.k_tran).unwrap();
            println!("  {} {} {:?}: lật ô (trước, sau) {d:?}", d.len(), g.loai, g.duoi);
        }
        ghi.push(format!("{}: trượt thêm {:?}\n  đổi {:#?}", d.ma, truot_them(&bb[0], &bb[1]), o_doi(&bb[0], &bb[1])));
    }
    println!("\n{}", ghi.join("\n"));
}

/// (3) Quét K HẰNG cho cả bảng của loại khớp có lật (mọi ô = c): số lật của cổng ở tư thế khó theo c — K có gỡ được
/// lật hay không, bất kể luật chọn bảng / biên kẹp nào.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn c_quet_k_hang_so() {
    let phu = xuong_phu::chuoi::mac_dinh();
    for (d, tt, loai) in [(CUC_TRI_2, "goi_120", "ban_le"), (CUC_TRI_1, "vai_150", "khop_cau"), (MAC_DINH, "goi_120", "ban_le")] {
        let nvp = them_theo_lap(&nap(&d).unwrap(), &CauHinhPhu::V1, &CauHinhLap::default()).unwrap();
        let ghi0 = xuong_phu::kieu::GhiPhu::doc_tu(&nvp).unwrap();
        let mut s = format!("{} {tt}:", d.ma);
        for c in [-0.6, -0.3, -0.15, -0.05, 0.0, 0.05, 0.15, 0.3, 0.6, 1.0] {
            let mut ghi = ghi0.clone();
            for g in ghi.iter_mut().filter(|g| g.loai == loai) {
                g.bang_k.as_mut().unwrap().k.iter_mut().for_each(|x| *x = c);
            }
            let mut nvc = nvp.clone();
            xuong_phu::kieu::GhiPhu::ghi_vao(&ghi, &mut nvc);
            let n: Vec<usize> = lat_o(&nvc, &phu, tt).iter().map(|x| x.1.len()).collect();
            s += &format!(" K{c}→{n:?}");
        }
        println!("{s}");
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn a_soi_luoi_nghi() {
    let goc = nap(&MAC_DINH).expect("Antonia");
    for d in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        soi_dang(&d, &goc);
    }
}
