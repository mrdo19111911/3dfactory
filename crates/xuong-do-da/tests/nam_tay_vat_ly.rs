//! Ứng viên tư thế "nắm tay vật lý" (DA đợt 12, vòng 2): ngón cái DẠNG ra rồi cuộn NGOÀI các ngón, góc đo/dựng theo
//! ĐÚNG trục và giới hạn của bảng khớp (`xuong-dong/src/gioi_han.rs` + `gioi_han_bang.rs` dòng 86–88). CHỈ ĐO/IN số.
//! - `tu_kiem_goc_bang`: dựng xoắn 10/gập 30/dạng 20 rồi đọc lại.
//! - `ung_vien_trong_gioi_han`: góc cả 3 khớp hai tay trong giới hạn; hở ≥ 0 với bán kính trung vị, ×1,15, phân vị 75 %.
//! - `bang_4_cau_hinh` (ignored): bảng `DO` 4 cấu hình × {cổng, ứng viên} + ô đổi trạng thái.
//! Chạy: `cargo test -p xuong-do-da --release --test nam_tay_vat_ly -- --nocapture --test-threads=1`
//! (thêm `--ignored` cho bảng).
#![allow(dead_code)]

mod chung_cong;
#[path = "nam_tay_vat_ly/ban_kinh.rs"]
mod ban_kinh;
#[path = "nam_tay_vat_ly/capsule.rs"]
mod capsule;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_vat_ly/da_phat.rs"]
mod da_phat;
#[path = "nam_tay_vat_ly/danh_doi.rs"]
mod danh_doi;
#[path = "nam_tay_vat_ly/do_bang.rs"]
mod do_bang;
#[path = "nam_tay_vat_ly/goc_bang.rs"]
mod goc_bang;
#[path = "nam_tay_vat_ly/tim.rs"]
mod tim;
#[path = "nam_tay_vat_ly/tim_kiem.rs"]
mod tim_kiem;

use capsule::{ho_cap_bk, TEN_CAP};
use chung_cong::antonia;
use ctx::Ca;
use goc_bang::{goc_bang, q_tu_truc, truc_bang, vuot, GH_CAI};
use tim::{ung_vien, Goc, Tay, LE_AN_TOAN};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::CauHinhNgon;

const LR: [&str; 2] = ["L", "R"];

/// Ca đo chính để TÌM: #14 + `GOC_GON` (cấu hình có ô nắm tay đạt, nên phạt da có nghĩa).
fn ca_tim() -> Ca {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    Ca::moi(&nvp, &CauHinhNgon::GOC_GON)
}

/// Bộ bán kính ràng buộc: (chỉ trung vị, trung vị + p75) của CẢ cấu hình mặc định (tắt ngón) lẫn `GOC_GON`.
fn bo_rb(cd: &Ca, cg: &Ca) -> (Vec<(String, Vec<f64>)>, Vec<(String, Vec<f64>)>) {
    let tv = vec![("trung vị mặc định".to_string(), cd.bk.clone()), ("trung vị GOC_GON".to_string(), cg.bk.clone())];
    let mut tat = tv.clone();
    tat.push(("p75 mặc định".to_string(), ban_kinh::phan_vi(cd, 0.75)));
    tat.push(("p75 GOC_GON".to_string(), ban_kinh::phan_vi(cg, 0.75)));
    (tv, tat)
}

fn ca_mac_dinh() -> Ca {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    Ca::moi(&nvp, &CauHinhNgon::default())
}

/// Tìm đối xứng trên `cg` (#14 + GOC_GON) với ràng buộc hở của cả hai cấu hình (`cd` = mặc định).
fn tim_goc(cg: &Ca, cd: &Ca) -> [Goc; 2] {
    let tg = cg.dang(&cg.tt_nam).tg;
    let (_, tat) = bo_rb(cd, cg);
    let t = [0, 1].map(|s| Tay::moi_voi(cg, &tg, s, &tat, LE_AN_TOAN));
    tim_kiem::tim_doi_xung(&t[0], &t[1])
}

fn dung_uv(ca: &Ca, g: &[Goc; 2]) -> TuTheChuan {
    let tg = ca.dang(&ca.tt_nam).tg;
    let t = [Tay::moi(ca, &tg, 0), Tay::moi(ca, &tg, 1)];
    ung_vien(ca, [&t[0], &t[1]], [&g[0], &g[1]])
}

fn in_ho(ten: &str, h: &[f64; 8]) {
    let v: Vec<String> = TEN_CAP.iter().zip(h).map(|(t, x)| format!("{t} {:+.1}", x * 1e3)).collect();
    println!("    {ten:<26}: {}", v.join(" | "));
}

/// Ba bộ bán kính: trung vị (cổng), trung vị × 1,15, phân vị 75 %.
fn bo_ban_kinh(ca: &Ca) -> Vec<(&'static str, Vec<f64>)> {
    vec![("trung vị", ca.bk.clone()), ("trung vị x1,15", ca.bk.iter().map(|x| x * 1.15).collect()), ("phân vị 75%", ban_kinh::phan_vi(ca, 0.75))]
}

fn in_goc(ca: &Ca, t: &TuTheChuan) -> f64 {
    let mut vmax = 0f64;
    for s in 0..2 {
        let mut m = String::new();
        for i in 0..3 {
            let g = goc_bang(ca, ca.dai[s][1][i], t.xoay[ca.dai[s][1][i]], true);
            let v = vuot(g, GH_CAI[i]);
            vmax = vmax.max(v);
            m += &format!(" {}[xoắn {:+.2} gập {:+.2} dạng {:+.2} vượt {:.3}]", ["CMC", "MCP", "IP"][i], g[0], g[1], g[2], v);
        }
        println!("  GÓC THEO BẢNG tay {}:{m}", LR[s]);
    }
    vmax
}

#[test]
fn tu_kiem_goc_bang() {
    let ca = ca_tim();
    for s in 0..2 {
        for i in 0..3 {
            let b = ca.dai[s][1][i];
            let q = q_tu_truc(&truc_bang(&ca, b, true), [10.0, 30.0, 20.0]);
            let g = goc_bang(&ca, b, q, true);
            println!("TUKIEM tay {} khớp {i}: đọc lại {g:.3?} (mong 10,30,20)", LR[s]);
            assert!((g[0] - 10.0).abs() < 1e-2 && (g[1] - 30.0).abs() < 1e-2 && (g[2] - 20.0).abs() < 1e-2, "tự kiểm lệch: {g:?}");
        }
    }
}

/// In số đo hình học (đầu cái → lưng, góc cái–lòng bàn) của ngón cái ở `tg`.
fn in_hinh(ten: &str, ca: &Ca, tg: &[Mat4]) {
    for s in 0..2 {
        let t = Tay::moi(ca, &ca.dang(&ca.tt_nam).tg, s);
        let c = &ca.dai[s][1];
        let h = t.do_tu_the_gioi(&[tg[c[0]], tg[c[1]], tg[c[2]]]);
        println!("  HÌNH {ten} tay {}: đầu cái → điểm mặt lưng {:.1} mm (trừ bán kính cái {:.1} mm) | góc cái–mặt phẳng lòng bàn {:.1}° | phía lưng {}", LR[s], h.xa * 1e3, h.xa_mat * 1e3, h.goc, h.lung);
    }
}

#[test]
#[ignore = "chậm: --release -- --ignored --nocapture"]
fn ung_vien_trong_gioi_han() {
    let cd = ca_mac_dinh();
    let ca = ca_tim();
    let g = tim_goc(&ca, &cd);
    for s in 0..2 {
        println!("tay {}: p(độ) = {:.2?} | khả thi {} | {}", LR[s], g[s].p, g[s].kha_thi, g[s].ghi_chu);
    }
    let (cong, uv_t) = (ca.dang(&ca.tt_nam).tg, dung_uv(&ca, &g));
    let uv = ca.dang(&uv_t).tg;
    in_hinh("cổng", &ca, &cong);
    in_hinh("ứng viên", &ca, &uv);
    let vmax = in_goc(&ca, &uv_t);
    if !g.iter().all(|x| x.kha_thi) {
        println!("KHONG_CO_NGHIEM: khung + bảng giới hạn không có nghiệm thoả mọi ràng buộc hở (xem ghi chú); in nghiệm gần nhất ở trên");
        return;
    }
    let mut loi: Vec<String> = Vec::new();
    let (cd_pose, cd_uv) = (cd.dang(&cd.tt_nam).tg, cd.dang(&dung_uv(&cd, &g)).tg);
    for (ten, c, tgc, tgu) in [("GOC_GON", &ca, &cong, &uv), ("mặc định", &cd, &cd_pose, &cd_uv)] {
        let (bk_tv, bk_75) = (c.bk.clone(), ban_kinh::phan_vi(c, 0.75));
        for (bt, bk) in [("trung vị", bk_tv), ("p75", bk_75)] {
            println!("  [{ten} / {bt}]");
            for s in 0..2 {
                let (hc, hu) = (ho_cap_bk(c, tgc, s, &bk), ho_cap_bk(c, tgu, s, &bk));
                in_ho(&format!("tay {} cổng", LR[s]), &hc);
                in_ho(&format!("tay {} ứng viên", LR[s]), &hu);
                for j in 0..5 {
                    if hu[j] < 0.0 { loi.push(format!("{ten}/{bt} tay {} {}: hở {:.2} mm < 0", LR[s], TEN_CAP[j], hu[j] * 1e3)) }
                }
                for j in 5..8 {
                    if hu[j] < hc[j] - 1e-9 { loi.push(format!("{ten}/{bt} tay {} {}: ngón dài tệ hơn cổng", LR[s], TEN_CAP[j])) }
                }
            }
        }
    }
    let gx = [0, 1].map(|s| ctx::doan_xuong(&uv[ca.dai[s][1][2]], ca.nv.khung.xuong[ca.dai[s][1][2]].dai).1);
    println!("  đối xứng gương: |đầu cái L − gương(đầu cái R)| = {:.2} mm", gx[0].distance(DVec3::new(-gx[1].x, gx[1].y, gx[1].z)) * 1e3);
    let c0 = Tay::moi(&ca, &cong, 0).do_tu_the_gioi(&[uv[ca.dai[0][1][0]], uv[ca.dai[0][1][1]], uv[ca.dai[0][1][2]]]);
    println!("  ĐÍCH cuộn sát (≤ 5 mm, ≤ 20°): tay L {:.1} mm {:.1}° → {}", c0.xa * 1e3, c0.goc, if c0.xa <= 5e-3 && c0.goc <= 20.0 { "ĐẠT" } else { "KHÔNG đạt" });
    assert!(vmax <= 1e-2, "góc vượt giới hạn bảng {vmax:.3}°");
    assert!(loi.is_empty(), "{loi:?}");
}

#[test]
#[ignore = "chậm: --release -- --ignored --nocapture"]
fn duong_danh_doi() {
    let cd = ca_mac_dinh();
    let ca = ca_tim();
    let tg = ca.dang(&ca.tt_nam).tg;
    let (tv, tat) = bo_rb(&cd, &ca);
    for s in 0..2usize {
        let t = Tay::moi_voi(&ca, &tg, s, &tat, LE_AN_TOAN);
        let cc = &ca.dai[s][1];
        let h = t.do_tu_the_gioi(&[tg[cc[0]], tg[cc[1]], tg[cc[2]]]);
        println!("DANHDOI cổng tay {}: xa {:.1} mm, góc {:.1}°, hở nhỏ nhất {:.1} mm", LR[s], h.xa * 1e3, h.goc, h.ho.iter().cloned().fold(f64::INFINITY, f64::min) * 1e3);
    }
    for d in danh_doi::duong(&ca, &tg, &tv, &tat) {
        let g = &d.g[0];
        println!("DANHDOI [{}] khả thi {} | xa {:.1} mm (trừ bán kính cái {:.1}) | góc {:.1}° | p_L {:.1?}\n      chặn: {}", d.nhan, g.kha_thi, g.xa * 1e3,
                 g.xa * 1e3 - ca.bk[ca.dai[0][1][2]] * 1e3, g.goc, g.p, d.chan);
    }
}

/// 4 cấu hình đo: (khoá, nhân vật + xương phụ, cấu hình ngón).
fn cau_hinh() -> Vec<(&'static str, NhanVat, CauHinhNgon)> {
    let goc = antonia();
    let p14 = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let p16 = xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap();
    vec![
        ("mac_dinh", p14.clone(), CauHinhNgon::default()),
        ("goc_gon", p14.clone(), CauHinhNgon::GOC_GON),
        ("goc_ke", p14, CauHinhNgon::GOC_KE),
        ("p16_goc_gon", p16, CauHinhNgon::GOC_GON),
    ]
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn bang_4_cau_hinh() {
    let cs = cau_hinh();
    let g = tim_goc(&Ca::moi(&cs[1].1, &cs[1].2), &ca_mac_dinh()); // tìm trên #14 + GOC_GON, ràng buộc cả mặc định
    for (s, x) in g.iter().enumerate() {
        println!("goc_tim tay {}: p(độ) = {:.2?} khả thi {} | {}", LR[s], x.p, x.kha_thi, x.ghi_chu);
    }
    for (ten, nvp, ch) in &cs {
        let ca = Ca::moi(nvp, ch);
        let (t_cong, t_uv) = (ca.tt_nam.clone(), dung_uv(&ca, &g));
        let nvn = xuong_phu::ngon::them_vao(nvp, ch).unwrap();
        let gt = xuong_do_da::cong::chay_cong_k(&nvn, &chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), xuong_do_da::kieu::CapCong::P, &xuong_do_da::cong::CauHinhCong::default());
        let n: Vec<_> = gt.o.iter().filter(|o| o.tu_the == "nam_tay").collect();
        let (dat, lat) = (n.iter().filter(|o| o.truot.is_empty()).count(), n.iter().map(|o| o.chi_so.lat as usize).sum::<usize>());
        let kc = do_bang::cham(&ca, &t_cong);
        assert_eq!((dat, lat), (kc[0].o_dat + kc[1].o_dat, kc[0].lat_o + kc[1].lat_o), "thước lặp lại lệch cổng thật");
        for (nhan, t) in [("cong", &t_cong), ("vl", &t_uv)] {
            let kq = do_bang::cham(&ca, t);
            let tg = ca.dang(t).tg;
            for s in 0..2 {
                let tay = Tay::moi(&ca, &ca.dang(&ca.tt_nam).tg, s);
                let c = &ca.dai[s][1];
                let h = tay.do_tu_the_gioi(&[tg[c[0]], tg[c[1]], tg[c[2]]]);
                println!("DO {nhan}_goc_cai_longban_deg_{ten}_{}={:.1}", LR[s], h.goc);
                println!("DO {nhan}_xa_dau_cai_mm_{ten}_{}={:.1}", LR[s], h.xa * 1e3);
            }
            println!("DO {nhan}_o_dat_{ten}={}", kq[0].o_dat + kq[1].o_dat);
            println!("DO {nhan}_lat_o_{ten}={}", kq[0].lat_o + kq[1].lat_o);
            for s in 0..2 {
                println!("DO {nhan}_lat_thuc_{ten}_{}={}", LR[s], kq[s].lat_thuc);
                println!("DO {nhan}_cum_{ten}_{}={}", LR[s], kq[s].cum);
                for (bt, bk) in bo_ban_kinh(&ca) {
                    let h = ho_cap_bk(&ca, &tg, s, &bk);
                    let m = h[..5].iter().cloned().fold(f64::INFINITY, f64::min);
                    println!("DO {nhan}_ho_cai_min_mm_{}_{ten}_{}={:.2}", bt.replace(' ', "_").replace(',', "").replace('%', ""), LR[s], m * 1e3);
                }
            }
        }
        let (a, b) = (do_bang::trang_thai(&ca, &t_cong), do_bang::trang_thai(&ca, &t_uv));
        for (x, y) in a.iter().zip(&b).filter(|(x, y)| x.2 != y.2) {
            println!("DOI {ten} ô {} (tay {}): cổng {} → UV {}\n      cổng {}\n      UV   {}", x.0, LR[x.1], x.2, y.2, x.3, y.3);
        }
        println!("  [{ten}] (xem DOI ở trên = ô đổi trạng thái đạt/trượt)");
    }
}
