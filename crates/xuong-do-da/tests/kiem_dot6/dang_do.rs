//! DA-5.1 (người kiểm): (f) tự đo golden hai dáng cực trị; (g) bảng 3 × 17 × 10 và phân loại ô trượt N thành A/B.

use crate::bang::{dung_bang, md, BangDang, COT};
use crate::dang::{nap, Dang, CUC_TRI_1, CUC_TRI_2, MAC_DINH};
use crate::kiem_dot6::{chay, co_phu, so_nan};
use xuong_do_da::cong::ban_kinh_vung::{cao, ti_le_co};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::nguong_chung_o;
use xuong_do_da::nguong::nhan_mm_chung;
use xuong_do_da::tu_the_chuan::TEN_17;
use xuong_do_da::{lat, xuyen};
use xuong_kieu::kieu::*;

/// Số đo golden một dáng: (cao, tỉ lệ đầu, #đỉnh, #tam, #NaN, #tam đảo so mốc, #cặp tự cắt lúc nghỉ).
fn do_dang(nv: &NhanVat, moc: &NhanVat) -> (f32, f32, usize, usize, usize, usize, usize) {
    let c = cao(&nv.dinh);
    let dau = nv.khung.vrm_xuong(TenVrm::Head).expect("head");
    let da = nv.da.as_ref().unwrap();
    let ys: Vec<f32> = (0..nv.dinh.len()).filter(|&v| {
        let (x, w) = da.hang(v);
        x.iter().zip(w).max_by(|a, b| a.1.total_cmp(b.1)).is_some_and(|(&b, _)| b as usize == dau)
    }).map(|v| nv.dinh[v].y).collect();
    let cao_dau = ys.iter().cloned().fold(f32::MIN, f32::max) - ys.iter().cloned().fold(f32::MAX, f32::min);
    let (pa, pb) = (lat::phap_mat(&moc.dinh, &moc.tam), lat::phap_mat(&nv.dinh, &nv.tam));
    let dao = pa.iter().zip(&pb).filter(|(a, b)| a.dot(**b) < 0.0).count();
    let nan = nv.dinh.iter().filter(|p| !p.is_finite()).count();
    (c, cao_dau / c, nv.dinh.len(), nv.tam.len(), nan, dao, xuyen::cap_tu_xuyen(&nv.dinh, &nv.tam).len())
}

/// (f) Golden ở repo: chiều cao ≥ 1,45; tỉ lệ đầu ≤ 1,05 × mặc định; cùng topology; tam đảo; cặp tự cắt vs mặc định.
#[test]
#[ignore = "nặng"]
fn f_do_golden_dang() {
    let moc = nap(&MAC_DINH).unwrap();
    let r0 = do_dang(&moc, &moc);
    println!("mặc định: cao {:.4} đầu/cao {:.4} đỉnh {} tam {} NaN {} đảo {} tự cắt {}", r0.0, r0.1, r0.2, r0.3, r0.4, r0.5, r0.6);
    for d in [CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&d).unwrap();
        let r = do_dang(&nv, &moc);
        println!("{}: cao {:.4} đầu/cao {:.4} (× mặc định {:.3}) đỉnh {} tam {} NaN {} đảo {} tự cắt {} (+{}); tam trùng Antonia: {}",
                 d.ma, r.0, r.1, r.1 / r0.1, r.2, r.3, r.4, r.5, r.6, r.6 as i64 - r0.6 as i64, nv.tam == moc.tam);
        assert!(r.0 >= 1.45 && r.1 <= 1.05 * r0.1, "{}: KHÔNG phải người lớn theo 2 tiêu chí", d.ma);
        assert_eq!((r.2, r.3, r.4, nv.tam == moc.tam), (36_030, 71_980, 0, true));
    }
}

fn te_nhieu(j: usize, a: f64, b: f64) -> bool {
    match j {
        0 | 1 | 7 => (a - b).abs() > 0.03 * b.abs().max(1e-9),
        8 | 9 => (a - b).abs() > 1.5,
        _ => (a - b).abs() > 3.0_f64.max(0.1 * b.abs()),
    }
}

/// Phân loại một dáng cực trị so với mặc định. Trả (A, B, C) dạng danh sách chuỗi.
fn phan_loai(m: &BangDang, e: &BangDang) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut a, mut b, mut c) = (vec![], vec![], vec![]);
    for (i, t) in TEN_17.iter().enumerate() {
        for (j, ten) in COT.iter().enumerate() {
            let (x, y) = (m.hang[i][j], e.hang[i][j]);
            if !(x.dat_n && !y.dat_n) {
                continue;
            }
            let s = format!("{t}/{ten} {:.3}→{:.3}{}", x.gia_tri, y.gia_tri, if x.dat_p && !y.dat_p { " [P mất]" } else { "" });
            let vot = (j == 2 || j == 3) && y.gia_tri >= x.gia_tri + 10.0 && y.gia_tri >= 2.0 * x.gia_tri;
            if (x.dat_p && !y.dat_p) || vot {
                b.push(s);
            } else if y.dat_p || !te_nhieu(j, y.gia_tri, x.gia_tri) {
                a.push(s);
            } else {
                c.push(s);
            }
        }
    }
    (a, b, c)
}

/// (g) Bảng 3 × 17 × 10, ngưỡng chung (w cắt có nhân cỡ không), phân loại A/B/C ô trượt N, ô P mất.
#[test]
#[ignore = "nặng"]
fn g_ba_dang_va_phan_loai() {
    let chay_dang = |d: &Dang| {
        let nvp = co_phu(&nap(d).unwrap());
        let kq = chay(&nvp, CapCong::N);
        assert_eq!(so_nan(&kq), 0, "{}: có NaN/vô cực", d.ma);
        let b = dung_bang(d.ma, &nvp, &kq);
        println!("{}", md(&b));
        (b, kq, ti_le_co(&nvp.dinh))
    };
    let (m, _, _) = chay_dang(&MAC_DINH);
    for d in [CUC_TRI_1, CUC_TRI_2] {
        let (e, kq, s) = chay_dang(&d);
        let (n, p) = (nhan_mm_chung(&nguong_chung_o(CapCong::N), s), nhan_mm_chung(&nguong_chung_o(CapCong::P), s));
        let c = &kq.chung;
        println!("{}: s {s:.4}; lệch T/P {:.3} mm (ngưỡng N {:?} P {:?}); w cắt {:?} (ngưỡng N {:?} P {:?}); lệch cắt (ngưỡng N {:?} P {:?}); N trượt chung {:?}",
                 d.ma, c.lech_trai_phai_mm, n.lech_trai_phai_mm, p.lech_trai_phai_mm, c.cat_k, n.cat_k_w_max, p.cat_k_w_max,
                 n.cat_k_lech_mm, p.cat_k_lech_mm, c.truot);
        let (a, b, cc) = phan_loai(&m, &e);
        let mut mat_p: Vec<String> = Vec::new();
        for (i, t) in TEN_17.iter().enumerate() {
            for (j, n) in COT.iter().enumerate() {
                if m.hang[i][j].dat_p && !e.hang[i][j].dat_p {
                    mat_p.push(format!("{t}/{n}"));
                }
            }
        }
        println!("{} ĐẾM: A {} B {} C {} (tổng N-mất {}); đạt P mặc định/cực trị {}/{}", d.ma, a.len(), b.len(), cc.len(),
                 a.len() + b.len() + cc.len(), m.dem().1, e.dem().1);
        println!("  A: {a:?}\n  B: {b:?}\n  C: {cc:?}\n  ô P đạt ở mặc định mà trượt ở cực trị ({}): {mat_p:?}", mat_p.len());
    }
}

/// (h) Ô nghi "luật không tổng quát": giá trị khi TẮT xương phụ vs BẬT, ba dáng. Phụ bật mà lật/xuyên/V xấu hơn hẳn
/// bản tắt ở dáng cực trị (không xấu ở mặc định) → lỗi do luật xương phụ; xấu cả khi tắt → lỗi lưới/trọng số nguồn.
#[test]
#[ignore = "nặng"]
fn h_nghi_van_tat_phu_vs_bat_phu() {
    let can = [("vai_90", 3), ("vai_90", 5), ("vai_150", 2), ("co_cui_40", 6), ("van_than_45", 2), ("van_than_45", 6),
               ("van_than_45", 1), ("goi_120", 0), ("goi_120", 2), ("nam_tay", 2), ("hang_90", 2), ("hang_90", 3)];
    for d in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&d).unwrap();
        let nvp = co_phu(&nv);
        let tat = dung_bang("tat", &nv, &crate::kiem_dot6::chay_khong_phu(&nv));
        let bat = dung_bang("bat", &nvp, &chay(&nvp, CapCong::N));
        let mut s = String::new();
        for (t, j) in can {
            let i = TEN_17.iter().position(|x| *x == t).unwrap();
            s += &format!(" {t}/{}: {:.3} → {:.3};", COT[j], tat.hang[i][j].gia_tri, bat.hang[i][j].gia_tri);
        }
        println!("{} (tắt phụ → bật phụ):{s}", d.ma);
    }
}
