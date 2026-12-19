//! Bảng TẮT/BẬT cờ `CauHinhCong::lat_mot_o` (đếm lật một lần, DA đợt 13) trên Antonia, LBS, k = 6, nền N v5. Chỉ ĐO/in.
//! Cấu hình: mặc định #14 (`them_mac_dinh`), #14 + ngón `GOC_GON`, #14 + `GOC_KE`. In mỗi `DO` một dòng:
//! P /67, N /67, nắm tay P /30 (tắt/bật); mọi ô đổi trạng thái (dòng `DOI`) kèm lật trước/sau.
//! `lap_chi_so_khac`: Σ theo ô so với số phần tử KHÁC NHAU trong hợp các vùng ô (mỗi tư thế) cho lật, xuyên, nếp,
//! giãn2, bẹp — đo xem chỉ số khác có bị đếm lặp không (không sửa).
//! Chạy: `cargo test -p xuong-do-da --release --test lat_mot_o_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, so_o_dat};
use std::collections::HashSet;
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, gan_tu_the, CauHinhCong, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::{gian, lat, nep, tu_the_chuan, xuyen};
use xuong_kieu::kieu::{Mat4, NhanVat, Vec3};
use xuong_phu::cau_hinh::them_mac_dinh;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

fn cac_cau_hinh() -> Vec<(&'static str, NhanVat)> {
    let nvp = them_mac_dinh(&antonia()).expect("dựng #14");
    let gg = them_vao(&nvp, &CauHinhNgon::GOC_GON).expect("GOC_GON");
    let gk = them_vao(&nvp, &CauHinhNgon::GOC_KE).expect("GOC_KE");
    vec![("mac_dinh", nvp), ("goc_gon", gg), ("goc_ke", gk)]
}

fn chay(nv: &NhanVat, cap: CapCong, bat: bool) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong { lat_mot_o: bat, ..Default::default() })
}

fn nhan(o: &KetQuaTuThe) -> &'static str {
    if o.truot.is_empty() { "ĐẠT" } else { "TRƯỢT" }
}

/// In các ô đổi trạng thái; trả (số ô trượt→đạt, số ô đạt→trượt, số ô lật đổi).
fn doi(ten: &str, cap: &str, a: &KetQuaCong, b: &KetQuaCong) -> (usize, usize, usize) {
    let (mut len, mut xuong, mut lat_doi) = (0, 0, 0);
    for (x, y) in a.o.iter().zip(&b.o) {
        assert_eq!((&x.tu_the, &x.vung), (&y.tu_the, &y.vung), "thứ tự ô khác");
        lat_doi += (x.chi_so.lat != y.chi_so.lat) as usize;
        let (dx, dy) = (x.truot.is_empty(), y.truot.is_empty());
        if dx == dy {
            continue;
        }
        let ghi = if dx { xuong += 1; " ← nhận thêm lật!" } else { len += 1; "" };
        println!("DOI {ten} {cap} {}/{}: {} → {} · lật {} → {} (ngưỡng {:?}) · còn trượt {:?}{ghi}", x.tu_the, x.vung, nhan(x), nhan(y),
                 x.chi_so.lat, y.chi_so.lat, y.nguong.lat_max, y.truot);
    }
    (len, xuong, lat_doi)
}

/// Ô nắm tay vẫn trượt LẬT khi bật (để biết còn thiếu gì).
fn con_truot_lat(ten: &str, b: &KetQuaCong) {
    for o in b.o.iter().filter(|o| o.tu_the == "nam_tay" && o.truot.iter().any(|t| t.contains("lat"))) {
        println!("  {ten} nắm tay còn trượt lật: {} lật {} (ngưỡng {:?}) trượt {:?}", o.vung, o.chi_so.lat, o.nguong.lat_max, o.truot);
    }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn bang_tat_bat_lat_mot_o() {
    for (ten, nv) in cac_cau_hinh() {
        let (p0, p1) = (chay(&nv, CapCong::P, false), chay(&nv, CapCong::P, true));
        let (n0, n1) = (chay(&nv, CapCong::N, false), chay(&nv, CapCong::N, true));
        let tong = p0.o.iter().filter(|o| o.tu_the == "nam_tay").count();
        let sl = |k: &KetQuaCong| k.o.iter().map(|o| o.chi_so.lat as u64).sum::<u64>();
        println!("===== {ten} ({} xương): Σ lật theo ô P tắt {} → bật {}", nv.khung.so_xuong(), sl(&p0), sl(&p1));
        println!("DO {ten}_p_tat={}", so_o_dat(&p0, None));
        println!("DO {ten}_p_bat={}", so_o_dat(&p1, None));
        println!("DO {ten}_n_tat={}", so_o_dat(&n0, None));
        println!("DO {ten}_n_bat={}", so_o_dat(&n1, None));
        println!("DO {ten}_nam_tay_p_tat={}", so_o_dat(&p0, Some("nam_tay")));
        println!("DO {ten}_nam_tay_p_bat={}", so_o_dat(&p1, Some("nam_tay")));
        println!("  (P /{}, N /{}, nắm tay /{tong}; toàn cục P {:?} N {:?})", p0.o.len(), n0.o.len(), p1.chung.truot, n1.chung.truot);
        let (lp, xp, dp) = doi(ten, "P", &p0, &p1);
        let (ln, xn, dn) = doi(ten, "N", &n0, &n1);
        println!("  P: trượt→đạt {lp}, đạt→trượt {xp}, ô có lật đổi {dp}; N: trượt→đạt {ln}, đạt→trượt {xn}, ô có lật đổi {dn}");
        println!("DO {ten}_dat_thanh_truot={}", xp + xn);
        con_truot_lat(ten, &p1);
    }
}

/// Σ theo ô và số phần tử khác nhau trong hợp, cho 5 chỉ số đếm của một tư thế.
#[derive(Default)]
struct Dem {
    tong: [usize; 5],
    hop: [usize; 5],
}

const TEN_DEM: [&str; 5] = ["lat", "xuyen", "nep", "gian2", "bep05"];

fn dem_tu_the(nv: &NhanVat, vds: &[VungDo], m: &[Mat4], moi: &[Vec3]) -> Dem {
    let mut d = Dem::default();
    let mut hop: [HashSet<Vec<u32>>; 5] = Default::default();
    for vd in vds {
        let t = &vd.tam_nhom;
        let ml = lat::mat_na_lat(nv, m, moi, t);
        let g = gian::chi_tiet_gian(&nv.dinh, moi, t);
        let bo = xuyen::tam_cham(&nv.dinh, t);
        let cap: Vec<Vec<u32>> = xuyen::cap_tu_xuyen(moi, t).into_iter().filter(|&(i, j)| !bo[i as usize] && !bo[j as usize])
            .map(|(i, j)| { let (a, b) = (t[i as usize], t[j as usize]); let (a, b) = if a < b { (a, b) } else { (b, a) }; [a, b].concat() }).collect();
        let canh: Vec<Vec<u32>> = nep::nep_gat(&nv.dinh, moi, t).canh.into_iter().map(|(a, b)| vec![a.min(b), a.max(b)]).collect();
        let theo_mat = |mn: &[bool]| t.iter().zip(mn).filter(|x| *x.1).map(|x| x.0.to_vec()).collect::<Vec<_>>();
        let tap = [theo_mat(&ml), cap, canh, theo_mat(&g.mat_na_gian), theo_mat(&g.mat_na_bep)];
        for (k, s) in tap.into_iter().enumerate() {
            d.tong[k] += s.len();
            hop[k].extend(s);
        }
    }
    d.hop = hop.map(|h| h.len());
    d
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn lap_chi_so_khac() {
    for (ten, nv) in cac_cau_hinh().into_iter().take(2) {
        let nvk = cat_nhan_vat(&nv, 6);
        let g = lbs(&nvk);
        let phu = xuong_phu::chuoi::mac_dinh();
        let mut tong = Dem::default();
        println!("===== {ten}: mỗi tư thế, chỉ số Σ theo ô / khác nhau trong hợp (tỉ lệ > 1 ⇒ đếm lặp)");
        for t in &tu_the_chuan::bo_17(&nvk).unwrap() {
            let (moi, _, m) = gan_tu_the(&nvk, g.as_ref(), &phu, t).unwrap();
            let vds: Vec<VungDo> = t.vung.iter().map(|v| chuan_bi_vung(&nvk, v)).collect();
            let d = dem_tu_the(&nvk, &vds, &m, &moi);
            let s: Vec<String> = (0..5).map(|k| format!("{} {}/{}", TEN_DEM[k], d.tong[k], d.hop[k])).collect();
            println!("  {:<14} ({} ô) {}", t.ten, t.vung.len(), s.join(" · "));
            for k in 0..5 {
                tong.tong[k] += d.tong[k];
                tong.hop[k] += d.hop[k];
            }
        }
        for k in 0..5 {
            println!("DO {ten}_lap_{}={:.3}", TEN_DEM[k], tong.tong[k] as f64 / tong.hop[k].max(1) as f64);
            println!("  {ten} {}: Σ ô {} / hợp {}", TEN_DEM[k], tong.tong[k], tong.hop[k]);
        }
    }
}
