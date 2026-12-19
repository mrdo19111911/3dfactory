//! Kiểm độc lập DONG-8.1 (người kiểm, không phải tác giả), trên KHUNG THẬT A (`antonia_e` + `tham_so_makima`) và
//! khung `antonia_e` mặc định: (a) mặc định PASS mọi chỉ tiêu bằng `do_tat_ca`; (c) biến thể tham số; (d) ngồi
//! (a_max, gai, đỉnh gia tốc một khung; khung giả khoá số cũ); FK riêng khớp `the_gioi_d`. Hình học riêng: `kiem_8_1b.rs`.
mod kiem_8_1_chung;
use kiem_8_1_chung::*;
use xuong_dong::gia::khung_gia;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::gia_toc::do_gia_toc_chi_tiet;
use xuong_dong_do::kieu::{bang_gioi_han, do_tat_ca, ds_vuot, nguong_cho};
use xuong_dong_do::than_trong_tam::{giat_than_quy_30, xoay_than};
use xuong_dong_tac::kieu::*;

fn bo(ten: &str) -> Box<dyn BoSinhDongTac> {
    danh_sach().into_iter().find(|b| b.ten() == ten).unwrap()
}

/// Chạy một ca, in một dòng, trả `Err(lý do)` nếu FAIL (kể cả sinh lỗi).
fn ca(k: &BoKhung, nhan: &str, ten: &str, ts: &ThamSo) -> Result<(), String> {
    let ra = match bo(ten).sinh(k, ts) {
        Ok(r) => r,
        Err(e) => {
            println!("{nhan:<46} LỖI sinh: {e}");
            return Err(format!("{nhan}: sinh lỗi {e}"));
        }
    };
    let ng = nguong_cho(ten);
    let (kq, dat) = do_tat_ca(k, &ra, &ng);
    let ld = ly_do_truot(&kq, &ng);
    println!(
        "{nhan:<46} {} truot {:.3} chim {:.1} lap {:.3} a {:.1} gai {:.2} dx {:.3}mm/{:.3}° vuot {:?}  {}",
        if dat { "PASS" } else { "FAIL" }, kq.truot_mm, kq.chim_mm, kq.lap_ti_so, kq.gia_toc_max, kq.gai, kq.doi_xung_mm, kq.doi_xung_do,
        kq.vuot_gioi_han, ld.join(",")
    );
    let mut xs: Vec<String> = ds_vuot(k, &ra.cd, &bang_gioi_han(), ng.gioi_han_do).iter()
        .map(|v| k.vrm_cua(v.xuong).map_or(k.xuong[v.xuong].ten.clone(), |t| t.ten().to_string())).collect();
    xs.sort();
    xs.dedup();
    if dat { Ok(()) } else { Err(format!("{nhan}: FAIL ở {ld:?} (vượt {:?}; xương {xs:?})", kq.vuot_gioi_han)) }
}

#[test]
fn fk_rieng_khop_the_gioi_d() {
    let k = khung(Kh::That45);
    for ten in ["di_bo", "chay", "ngoi", "quay_nguoi"] {
        let ra = bo(ten).sinh(k, &ThamSo::moi(30.0)).unwrap();
        let mut lech = 0.0f64;
        for f in (0..ra.cd.so_khung).step_by(3) {
            let (a, b) = (fk(k, &ra.cd, f), the_gioi_d(k, &ra.cd, f));
            for i in 0..k.so_xuong() {
                lech = lech.max((a[i].w_axis - b[i].w_axis).abs().max_element()).max((a[i].y_axis - b[i].y_axis).abs().max_element());
            }
        }
        println!("FK riêng vs the_gioi_d / {ten}: lệch {lech:.2e}");
        assert!(lech < 1e-6, "{ten}: FK riêng lệch {lech}");
    }
}

#[test]
fn a_mac_dinh_moi_dong_tac_pass_khung_that() {
    let mut loi = Vec::new();
    for (ten_k, kh) in [("thật A hạ tay 45", Kh::That45), ("thật A hạ tay 0 (T)", Kh::That0), ("antonia_e ThamSo::default hạ 45", Kh::MacDinh45)] {
        println!("== {ten_k}");
        let k = khung(kh);
        for b in danh_sach() {
            if let Err(e) = ca(k, &format!("{ten_k}/{}", b.ten()), b.ten(), &ThamSo::moi(30.0)) {
                loi.push(e);
            }
        }
    }
    assert!(loi.is_empty(), "mặc định FAIL:\n{}", loi.join("\n"));
}

fn bien_the() -> Vec<(String, &'static str, ThamSo)> {
    let t = |ten: &'static str, g: Vec<(&'static str, f64)>| {
        let mut ts = ThamSo::moi(30.0);
        let mut nhan = ten.to_string();
        for (k, v) in g {
            ts = ts.dat(k, v);
            nhan += &format!(" {k}={v}");
        }
        (nhan, ten, ts)
    };
    let mut v = Vec::new();
    for (tc, sb) in [(0.6, 0.4), (1.0, 0.55), (1.2, 0.5), (1.2, 0.65), (1.4, 0.7), (1.8, 0.75), (1.6, 0.85), (2.0, 0.95), (2.4, 1.0)] {
        v.push(t("di_bo", vec![("toc_do", tc), ("sai_buoc", sb)]));
    }
    v.push(t("di_bo", vec![("tai_cho", 0.0)]));
    v.push(t("di_bo", vec![("goi_tru", 1.0)]));
    v.push(t("di_bo", vec![("giu_co_chan", 1.0)]));
    for (tc, tl) in [(2.5, 1.22), (3.5, 0.85), (3.5, 1.0), (3.5, 1.5), (3.5, 1.7), (5.0, 1.22), (5.0, 1.7), (4.0, 1.3)] {
        v.push(t("chay", vec![("toc_do", tc), ("ti_le_sai", tl)]));
    }
    for (b, h) in [(0.10, 3.5), (0.25, 3.5), (0.15, 3.5)] {
        v.push(t("chay", vec![("ti_le_bay", b), ("toc_do", h)]));
    }
    v.push(t("chay", vec![("tai_cho", 0.0)]));
    for bt in [0.0, 1.0] {
        for (nh, dd, ck) in [(3.0, 0.0, 2.0), (8.0, 0.03, 10.0), (5.0, 0.01, 6.0)] {
            v.push(t("dung_nghi", vec![("ben_tru", bt), ("nghieng_hong", nh), ("dung_dua", dd), ("chu_ky", ck)]));
        }
    }
    for (g, sb, gy) in [(90.0, 3.0, 1.5), (-90.0, 3.0, 1.5), (180.0, 4.0, 2.0), (-180.0, 4.0, 2.0), (45.0, 1.0, 0.6), (-45.0, 2.0, 1.0), (120.0, 6.0, 4.0), (30.0, 1.0, 4.0)] {
        v.push(t("quay_nguoi", vec![("goc", g), ("so_buoc", sb), ("giay", gy)]));
    }
    for (c, gx, gg, gl) in [(0.40, 1.5, 1.0, 1.5), (0.55, 1.5, 1.0, 1.5), (0.45, 0.8, 0.0, 0.8), (0.50, 3.0, 5.0, 3.0)] {
        v.push(t("ngoi", vec![("cao_ghe", c), ("giay_xuong", gx), ("giay_giu", gg), ("giay_len", gl)]));
    }
    v.push(t("ngoi", vec![("giu_lap", 1.0)]));
    for ck in [2.0, 8.0] {
        v.push(t("tho", vec![("chu_ky", ck)]));
    }
    v
}

/// Dung sai trần của sổ TỒN: trần = số đo (vòng 3, 2026-12-12) × (1 + TON_TL) + TON_TD (cùng đơn vị chỉ tiêu).
const TON_TL: f64 = 0.02;
const TON_TD: f64 = 0.05;
/// Số khung vượt giới hạn được thêm tối đa so với số đo.
const TON_KHUNG: f64 = 2.0;

/// SỔ TỒN (VÒNG 3 — người kiểm, 2026-12-12): MỌI ca FAIL của `bien_the()` trên 4 khung, kèm số đo các chỉ tiêu trượt
/// (gioi_han = độ vượt lớn nhất °, gioi_han_khung = số khung vượt, gia_toc m/s², doi_xung_mm, tt_ngoai_de mm).
/// Nhóm: "trước" = cũng FAIL trên khung giả (có từ trước 8.1); "sải dài" = di_bo sai_buoc ≥ 0,75 vượt cổ chân pha bàn phẳng;
/// "chạy rộng" = chay ti_le_sai ≥ 1,5 vượt cổ chân; "ghế 0,40" = ngồi ghế thấp khung thật (trọng tâm sau gót).
fn so_ton() -> Vec<(&'static str, &'static str, Vec<(&'static str, f64)>)> {
    let (g, gk) = ("gioi_han", "gioi_han_khung");
    let mut v = Vec::new();
    let di = |a: f64, b: f64, c: f64| vec![("gia_toc", a), (g, b), (gk, c)];
    for (kh, a, b, c, d, e) in [("giả", 72.3, 82.7, 142.6, 91.1, 130.4), ("macdinh45", 66.3, 60.8, 129.5, 101.4, 126.7)] {
        v.push((kh, "di_bo toc_do=1.2 sai_buoc=0.5", vec![("gia_toc", a)]));
        v.push((kh, "di_bo toc_do=1.4 sai_buoc=0.7", vec![("gia_toc", b)]));
        let (gh, gt) = if kh == "giả" { ([5.3336, 15.7096, 28.4115, 36.4085], [6.0, 22.0, 24.0, 24.0]) } else { ([4.7554, 12.8534, 23.3714, 29.9075], [6.0, 18.0, 22.0, 22.0]) };
        v.push((kh, "di_bo toc_do=1.8 sai_buoc=0.75", di(c, gh[0], gt[0])));
        v.push((kh, "di_bo toc_do=1.6 sai_buoc=0.85", di(d, gh[1], gt[1])));
        v.push((kh, "di_bo toc_do=2 sai_buoc=0.95", di(e, gh[2], gt[2])));
        v.push((kh, "di_bo toc_do=2.4 sai_buoc=1", di(if kh == "giả" { 189.3 } else { 188.5 }, gh[3], gt[3])));
        v.push((kh, "di_bo goi_tru=1", vec![("gia_toc", if kh == "giả" { 96.8 } else { 67.4 })]));
    }
    for kh in ["A45", "A0"] {
        v.push((kh, "di_bo toc_do=1.2 sai_buoc=0.5", vec![("gia_toc", 68.7)]));
        v.push((kh, "di_bo toc_do=1.8 sai_buoc=0.75", di(101.4, 7.3886, 6.0)));
        let mut x = di(89.0, 13.5171, 20.0);
        x.push(("doi_xung_mm", 1.135));
        v.push((kh, "di_bo toc_do=1.6 sai_buoc=0.85", x));
        let mut x = di(126.3, 22.5389, 22.0);
        x.push(("doi_xung_mm", 2.001));
        v.push((kh, "di_bo toc_do=2 sai_buoc=0.95", x));
        let mut x = di(188.7, 29.0525, 22.0);
        x.push(("doi_xung_mm", 2.306));
        v.push((kh, "di_bo toc_do=2.4 sai_buoc=1", x));
        v.push((kh, "chay toc_do=3.5 ti_le_sai=1.7", vec![(g, 25.5522), (gk, 22.0)]));
        v.push((kh, "chay toc_do=5 ti_le_sai=1.7", vec![(g, 22.6272), (gk, 18.0)]));
        v.push((kh, "ngoi cao_ghe=0.4 giay_xuong=1.5 giay_giu=1 giay_len=1.5", vec![("tt_ngoai_de", if kh == "A45" { 6.27 } else { 7.81 })]));
    }
    v.push(("macdinh45", "chay toc_do=3.5 ti_le_sai=1.5", vec![(g, 10.0801), (gk, 14.0)]));
    v.push(("macdinh45", "chay toc_do=3.5 ti_le_sai=1.7", vec![(g, 19.5984), (gk, 24.0)]));
    v.push(("macdinh45", "chay toc_do=5 ti_le_sai=1.7", vec![(g, 20.6279), (gk, 18.0)]));
    v
}

fn chi_so(kq: &xuong_dong_do::kieu::KetQuaDo, ten: &str) -> f64 {
    match ten {
        "gia_toc" => kq.gia_toc_max,
        "gioi_han" => kq.vuot_gioi_han.1,
        "gioi_han_khung" => kq.vuot_gioi_han.0 as f64,
        "doi_xung_mm" => kq.doi_xung_mm,
        "tt_ngoai_de" => kq.tt_ngoai_de_mm,
        _ => f64::NAN,
    }
}

#[test]
fn c_bien_the_ha_tay_va_tham_so() {
    // VÒNG 3: tách (a) PHẢI ĐẠT — mọi ca không có trong sổ tồn, trên khung giả + 3 khung thật, chấm cứng; (b) TỒN đã biết —
    // mỗi tồn khoá số hiện tại làm TRẦN (tệ hơn → đỏ; tốt hơn hẳn → in nhắc cập nhật sổ, KHÔNG tự xoá khỏi sổ).
    let ds = bien_the();
    let ton = so_ton();
    let (mut loi, mut nhac, mut gap) = (Vec::new(), Vec::new(), vec![false; ton.len()]);
    let gia = khung_gia(0, true, &[]);
    for (ten_k, k) in [("giả", &gia), ("A45", khung(Kh::That45)), ("A0", khung(Kh::That0)), ("macdinh45", khung(Kh::MacDinh45))] {
        println!("== biến thể trên {ten_k}");
        for (nhan, ten, ts) in &ds {
            let r = ca(k, &format!("{ten_k}/{nhan}"), ten, ts);
            let Some(j) = ton.iter().position(|t| t.0 == ten_k && t.1 == nhan.as_str()) else {
                if let Err(e) = r { loi.push(format!("PHẢI ĐẠT: {e}")); }
                continue;
            };
            gap[j] = true;
            let ra = bo(ten).sinh(k, ts).unwrap();
            let ng = nguong_cho(ten);
            let (kq, _) = do_tat_ca(k, &ra, &ng);
            let ld = ly_do_truot(&kq, &ng);
            for l in &ld {
                if !ton[j].2.iter().any(|c| c.0 == *l) { loi.push(format!("TỒN {ten_k}/{nhan}: chỉ tiêu MỚI trượt '{l}'")); }
            }
            for &(c, so) in &ton[j].2 {
                let (x, tran) = (chi_so(&kq, c), if c == "gioi_han_khung" { so + TON_KHUNG } else { so * (1.0 + TON_TL) + TON_TD });
                println!("   TỒN {ten_k}/{nhan} {c}: đo {x:.4} trần {tran:.4} (sổ {so})");
                if !(x <= tran) { loi.push(format!("TỒN TỆ HƠN {ten_k}/{nhan} {c}: {x:.4} > trần {tran:.4}")); }
                if x < 0.9 * so || !ld.contains(&if c == "gioi_han_khung" { "gioi_han" } else { c }) { nhac.push(format!("{ten_k}/{nhan} {c}: {x:.4} (sổ {so})")); }
            }
        }
    }
    for (j, t) in ton.iter().enumerate() {
        if !gap[j] { loi.push(format!("sổ tồn có ca không còn trong bien_the(): {}/{}", t.0, t.1)); }
    }
    println!("Sổ tồn {} ca; nhắc cập nhật (tốt hơn hẳn / đã đạt): {nhac:?}", ton.len());
    assert!(loi.is_empty(), "{}", loi.join("\n"));
}

/// Gia tốc từng xương (m/s²) bằng sai phân bậc hai trên FK RIÊNG: (a_max, khung, xương).
fn gia_toc_rieng(k: &BoKhung, cd: &ChuyenDong) -> (f64, usize, String) {
    let tg = fk_het(k, cd);
    let (fps, n) = (cd.fps as f64, cd.so_khung);
    let mut best = (0.0, 0, 0);
    for i in 0..k.so_xuong() {
        for f in 1..n - 1 {
            let a = (tg[f + 1][i].w_axis - 2.0 * tg[f][i].w_axis + tg[f - 1][i].w_axis).truncate().length() * fps * fps;
            if a > best.0 { best = (a, f, i); }
        }
    }
    (best.0, best.1, k.xuong[best.2].ten.clone())
}

/// "Giật" của thân khi ngồi xuống: tốc độ xoay (độ/khung) lớn nhất của spine/chest/upperChest/neck/head trên FK RIÊNG,
/// so với trung vị tốc độ xoay của cùng xương trong đoạn ngồi xuống. Trả (tốc độ max, khung, trung vị, xương).
fn giat_than(k: &BoKhung, ra: &DongTacRa) -> (f64, usize, f64, TenVrm) {
    let nx = (ra.moc.iter().find(|m| m.0 == "cham_ghe").unwrap().1 * ra.cd.fps as f64).round() as usize;
    let tg = fk_het(k, &ra.cd);
    let mut kq: (f64, usize, f64, TenVrm) = (0.0, 0, 0.0, TenVrm::Spine);
    for t in [TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest, TenVrm::Neck, TenVrm::Head] {
        let Some(i) = k.vrm_xuong(t) else { continue };
        let q = |f: usize| glam::DQuat::from_mat3(&glam::DMat3::from_mat4(tg[f][i]));
        let mut v: Vec<f64> = (0..nx).map(|f| 2.0 * q(f).dot(q(f + 1)).abs().min(1.0).acos().to_degrees()).collect();
        let (mx, fm) = v.iter().enumerate().fold((0.0, 0), |m, (f, &x)| if x > m.0 { (x, f) } else { m });
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let tv = v[v.len() / 2];
        if mx / tv.max(0.05) > kq.0 / kq.2.max(0.05) || kq.0 == 0.0 { kq = (mx, fm, tv, t); }
    }
    kq
}

#[test]
fn d_ngoi_gia_toc_gai_giat_than() {
    let gia = khung_gia(0, true, &[]);
    let ra = bo("ngoi").sinh(&gia, &ThamSo::moi(30.0)).unwrap();
    let t = do_gia_toc_chi_tiet(&gia, &ra.cd);
    println!("ngồi khung GIẢ: a_max {:.2} (khung {}, khớp {}) gai {:.2}", t.max, t.khung, t.khop, t.gai);
    // Số trước đợt sửa (DONG-7.5 vòng 3, chạy lại 2026-12-12 trước đợt): 108.09 / 1.56. Vòng 1 khoá "như cũ".
    // VÒNG 2 (người kiểm vòng 2, 2026-12-12): ngồi được VIẾT LẠI để sửa lỗi giật thân/trọng tâm (DONG-8.1 vòng 1 trượt) nên
    // số khung giả đổi là hệ quả của việc sửa lỗi; khoá cũ đổi thành BẤT BIẾN: không xấu hơn cũ và trong ngưỡng gai ≤ 4.
    assert!(t.max <= 108.09 + 0.05 && t.gai <= 4.0, "ngồi khung giả xấu hơn cũ / vượt ngưỡng: a_max {} (cũ 108,09) gai {}", t.max, t.gai);
    let mut giat = Vec::new();
    for (ten_k, k) in [("giả", gia), ("thật45", khung(Kh::That45).clone()), ("thật0", khung(Kh::That0).clone()), ("macdinh45", khung(Kh::MacDinh45).clone())] {
        for (nhan, ts) in [("mặc định", ThamSo::moi(30.0)), ("nhanh 0.8s", ThamSo::moi(30.0).dat("giay_xuong", 0.8).dat("giay_len", 0.8)),
                           ("ghế 0.55", ThamSo::moi(30.0).dat("cao_ghe", 0.55)), ("ghế 0.40", ThamSo::moi(30.0).dat("cao_ghe", 0.40))] {
            let ra = bo("ngoi").sinh(&k, &ts).unwrap();
            let (am, f, x) = gia_toc_rieng(&k, &ra.cd);
            let td = do_gia_toc_chi_tiet(&k, &ra.cd);
            let (mx, fg, tv, xg) = giat_than(&k, &ra);
            println!("ngồi {ten_k}/{nhan}: a_max riêng {am:.1} (khung {f}/{} xương {x}); công cụ {:.1} gai {:.2}; xoay thân max {mx:.1}°/khung ở khung {fg} ({xg:?}), trung vị {tv:.2}°",
                     ra.cd.so_khung, td.max, td.gai);
            assert!(td.gai <= 4.0, "{ten_k}/{nhan}: gai {} > 4", td.gai);
            // VÒNG 3 (người kiểm, theo điều phối): BỎ tiêu chí tạm vòng 1 "tốc độ xoay thân đỉnh > 4 × trung vị" (chỉ còn in
            // số cũ ở dòng trên) và THAY bằng thước giật thân ĐÃ CHỐT: max |v[f+1] − v[f]| Hips..Head quy 30 fps ≤ 1°/khung.
            let tg = fk_het(&k, &ra.cd);
            let j30 = giat_than_quy_30(&xoay_than(&k, &ra.cd, &tg, None));
            println!("   → thước chốt: giật thân {j30:.3}°/khung@30 (≤ 1); tiêu chí tạm cũ: đỉnh {mx:.2} / trung vị {tv:.3} = {:.0}×", mx / tv.max(1e-9));
            if !(j30 <= 1.0) { giat.push(format!("{ten_k}/{nhan}: giật thân {j30:.3}°/khung@30 > 1 (đỉnh tốc độ {mx:.1}°/khung khung {fg}, a_max {am:.0})")); }
        }
    }
    assert!(giat.is_empty(), "ngồi có khung giật (thước chốt):\n{}", giat.join("\n"));
}
