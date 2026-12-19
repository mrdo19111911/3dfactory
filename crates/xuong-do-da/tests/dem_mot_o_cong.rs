//! Bảng TẮT / CHỈ LẬT / CẢ 5 CHỈ SỐ cho đếm một lần theo ô (`CauHinhCong::{lat_mot_o, dem_mot_o}`, DA đợt 13 vòng 2).
//! Antonia, LBS, k = 6, nền N v5. Cấu hình: #14 (`them_mac_dinh` LÚC CHẠY), #14 + `GOC_GON`, #14 + `GOC_KE`,
//! #18 + #16 (`them_theo_18(DE_XUAT_18 + k_doan_chi)`), #14 tường minh (`them_theo(DE_XUAT_14)`). Ba chế độ so trong CÙNG một lần chạy. Chỉ ĐO/in:
//! mỗi `DO` một dòng (P /67, N /67, nắm tay P /30), mọi ô đổi trạng thái (`DOI`, kèm 5 số đếm trước/sau).
//! Dòng `TRANG_THAI` ghi số xương + V/V0 ô nắm tay `thumb.02.L` để biết cổng/tư thế đang ở bản nào.
//! Chạy: `cargo test -p xuong-do-da --release --test dem_mot_o_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs, so_o_dat};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh_18::{them_theo_18, CauHinhPhu18, DE_XUAT_18};
use xuong_phu::ngon::{them_vao, CauHinhNgon};

const CHE_DO: [(&str, bool, bool); 3] = [("tat", false, false), ("lat", true, false), ("ca5", true, true)];

fn cau_hinh() -> Vec<(&'static str, NhanVat)> {
    let goc = antonia();
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&goc).expect("mặc định");
    let gg = them_vao(&nvp, &CauHinhNgon::GOC_GON).expect("GOC_GON");
    let gk = them_vao(&nvp, &CauHinhNgon::GOC_KE).expect("GOC_KE");
    let p18 = them_theo_18(&goc, &CauHinhPhu18 { k_doan_chi: true, ..DE_XUAT_18 }).expect("#18+#16");
    let p14 = xuong_phu::cau_hinh::them_theo(&goc, &xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14).expect("#14");
    vec![("mac_dinh", nvp), ("goc_gon", gg), ("goc_ke", gk), ("p18_16", p18), ("p14", p14)]
}

fn chay(nv: &NhanVat, cap: CapCong, lat: bool, khac: bool) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong { lat_mot_o: lat, dem_mot_o: khac, ..Default::default() })
}

fn dem(c: &ChiSo) -> [u32; 5] {
    [c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05]
}

/// In ô đổi trạng thái `a` → `b`; trả (trượt→đạt, đạt→trượt).
fn doi(nhan: &str, a: &KetQuaCong, b: &KetQuaCong) -> (usize, usize) {
    let (mut len, mut xuong) = (0, 0);
    for (x, y) in a.o.iter().zip(&b.o) {
        assert_eq!((&x.tu_the, &x.vung), (&y.tu_the, &y.vung), "thứ tự ô khác");
        let (dx, dy) = (x.truot.is_empty(), y.truot.is_empty());
        if dx == dy {
            continue;
        }
        if dx { xuong += 1 } else { len += 1 }
        println!("DOI {nhan} {}/{}: {} → {} · [lật,xuyên,nếp,giãn2,bẹp] {:?} → {:?} · trượt {:?} → {:?}", x.tu_the, x.vung,
                 if dx { "ĐẠT" } else { "TRƯỢT" }, if dy { "ĐẠT" } else { "TRƯỢT" }, dem(&x.chi_so), dem(&y.chi_so), x.truot, y.truot);
    }
    (len, xuong)
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn bang_dem_mot_o() {
    for (cfg, nv) in cau_hinh() {
        let p: Vec<KetQuaCong> = CHE_DO.iter().map(|c| chay(&nv, CapCong::P, c.1, c.2)).collect();
        let n: Vec<KetQuaCong> = CHE_DO.iter().map(|c| chay(&nv, CapCong::N, c.1, c.2)).collect();
        let v_cai = p[0].o.iter().find(|o| o.tu_the == "nam_tay" && o.vung == "thumb.02.L").map(|o| o.chi_so.v_v0);
        println!("===== {cfg}\nTRANG_THAI {cfg}: {} xương; nam_tay/thumb.02.L V/V0 = {v_cai:?}; toàn cục P {:?}", nv.khung.so_xuong(), p[0].chung.truot);
        let tong = p[0].o.iter().filter(|o| o.tu_the == "nam_tay").count();
        for (i, (cd, _, _)) in CHE_DO.iter().enumerate() {
            let s: Vec<u64> = (0..5).map(|k| p[i].o.iter().map(|o| dem(&o.chi_so)[k] as u64).sum()).collect();
            println!("DO {cfg}_p_{cd}={}", so_o_dat(&p[i], None));
            println!("DO {cfg}_n_{cd}={}", so_o_dat(&n[i], None));
            println!("DO {cfg}_nam_tay_p_{cd}={}", so_o_dat(&p[i], Some("nam_tay")));
            println!("  {cfg} {cd}: P /{} N /{} nắm tay /{tong}; Σ P [lật,xuyên,nếp,giãn2,bẹp] = {s:?}", p[i].o.len(), n[i].o.len());
        }
        let mut xuong = 0;
        for i in 1..3 {
            let cd = CHE_DO[i].0;
            let (lp, xp) = doi(&format!("{cfg} P tat→{cd}"), &p[0], &p[i]);
            let (ln, xn) = doi(&format!("{cfg} N tat→{cd}"), &n[0], &n[i]);
            println!("  {cfg} tat→{cd}: P trượt→đạt {lp}, đạt→trượt {xp}; N trượt→đạt {ln}, đạt→trượt {xn}");
            xuong += xp + xn;
        }
        println!("DO {cfg}_dat_thanh_truot={xuong}");
        for o in p[2].o.iter().filter(|o| o.tu_the == "nam_tay" && !o.truot.is_empty()) {
            println!("  {cfg} ca5 nắm tay còn trượt: {} {:?} đếm {:?} V {:.3}", o.vung, o.truot, dem(&o.chi_so), o.chi_so.v_v0);
        }
    }
}
