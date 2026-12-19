//! Đo nguồn đích "vc" (giải va chạm da–da, cờ `CauHinhDich::va_cham`) trên Antonia + xương phụ mặc định (không ngón),
//! cổng P, k = 6 — cùng thước với `antonia.rs` / `ngoai_mau_cong.rs`:
//! 1. `cong_p_tat_bat_vc`: ô P tại mẫu khi hình sửa cờ TẮT / BẬT, 4 ô da chạm da (háng 90° và ngồi xổm, đùi T/P),
//!    ô tệ đi > 5 % so lưới LBS + phụ (luật `cham::te_hon`), lệch T/P, |V thân − 1|, số hình, thời gian dựng thêm.
//! 2. `ngoai_mau_vc`: bộ ngoài mẫu của `ngoai_mau_cong.rs` (chép nguyên ca + cách đo, chỉ đổi cờ BẬT):
//!    `DO so_o_te_di_vc=` phải 0.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test va_cham_cong -- --ignored --nocapture --test-threads=1`.
//! Đặt `XUONG_HS_GIO=1` để in số cặp xuyên trước/sau giải ở mỗi tư thế (dòng `VC ...`).

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;
#[path = "kiem_da_4_ngoai_mau/tu_the.rs"]
mod tu_the;

use std::cell::RefCell;
use tu_the::{dung, Phan, Phan::*};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::{CapCong, ChiSo, KetQuaCong};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_hinh_sua::cham::{te_hon, Bien};
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::va_cham::CauHinhVaCham;
use xuong_hinh_sua::GanHinhSua;
use xuong_phu::kieu::XuongPhu;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

fn ch_bat() -> CauHinhDich {
    CauHinhDich { va_cham: Some(CauHinhVaCham::default()), ..CauHinhDich::default() }
}

/// Cổng P với hình sửa dựng theo `ch`; trả (kết quả cổng, số hình, hình/khớp max, giây dựng hình).
fn cong_hs(nvp: &NhanVat, phu: &[Box<dyn XuongPhu>], ch: &CauHinhDich) -> (KetQuaCong, usize, usize, f64) {
    let luu = RefCell::new((0, 0, 0.0));
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        let t = std::time::Instant::now();
        let kq = dung_dich(nvk, phu, ch).expect("chọn đích");
        let (bo, _) = sinh(nvk, &kq.mau).expect("sinh hình");
        *luu.borrow_mut() = (bo.so_hinh(), bo.hinh_moi_khop_max(), t.elapsed().as_secs_f64());
        Box::new(GanHinhSua::moi(lbs(nvk), bo, nvk))
    };
    let kq = chay_cong_k(nvp, &tao, phu, CapCong::P, &CauHinhCong::default());
    let (a, b, c) = luu.into_inner();
    (kq, a, b, c)
}

fn dem(k: &KetQuaCong) -> usize {
    k.o.iter().filter(|o| o.truot.is_empty()).count()
}

/// Ô thứ i có tên xương VRM chứa "UpperLeg" ở tư thế háng 90 / ngồi xổm (4 ô da chạm da).
fn la_o_cham(nv: &NhanVat, tu_the: &str, vung: &str) -> bool {
    (tu_the == "hang_90" || tu_the == "ngoi_xom") && nv.khung.vi_tri(vung).and_then(|i| nv.khung.vrm_cua(i)).is_some_and(|t| t.ten().contains("UpperLeg"))
}

fn dong_o(c: &ChiSo) -> String {
    format!("V {:.3} lat {} xuy {} bep {} nep {} loi {:.2} lom {:.2}", c.v_v0, c.lat, c.xuyen_them, c.bep05, c.nep_moi, c.loi_mm, c.lom_mm)
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn cong_p_tat_bat_vc() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("xương phụ mặc định");
    let phu = xuong_phu::chuoi::mac_dinh();
    assert_eq!(CauHinhDich::default().va_cham, None, "cờ vc phải mặc định TẮT");
    let goc = chay_cong_k(&nvp, &lbs, &phu, CapCong::P, &CauHinhCong::default());
    let (tat, h0, k0, s0) = cong_hs(&nvp, &phu, &CauHinhDich::default());
    let (bat, h1, k1, s1) = cong_hs(&nvp, &phu, &ch_bat());
    let bien = Bien::default();
    let (mut te_bat, mut cham_dat) = (0, 0);
    for ((g, a), b) in goc.o.iter().zip(&tat.o).zip(&bat.o) {
        let xau = te_hon(&g.chi_so, &b.chi_so, &bien);
        te_bat += usize::from(!xau.is_empty());
        if !xau.is_empty() {
            println!("te_di {} {} {:?}", b.tu_the, b.vung, xau);
        }
        if la_o_cham(&nvp, &a.tu_the, &a.vung) {
            cham_dat += usize::from(b.truot.is_empty());
            println!("o_cham {} {} | tat {} truot {:?} | bat {} truot {:?}", a.tu_the, a.vung, dong_o(&a.chi_so), a.truot, dong_o(&b.chi_so), b.truot);
        }
    }
    for o in bat.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("con truot {} {} {:?}", o.tu_the, o.vung, o.truot);
    }
    println!("DO so_o_p_lbs={}", dem(&goc));
    println!("DO so_o_p_tat={}", dem(&tat));
    println!("DO so_o_p_bat={}", dem(&bat));
    println!("DO o_cham_dat_bat={cham_dat}");
    println!("DO so_o_te_di_trong_mau_vc={te_bat}");
    println!("DO lech_tp_tat_mm={}", tat.lech_trai_phai_mm);
    println!("DO lech_tp_bat_mm={}", bat.lech_trai_phai_mm);
    println!("DO v_than_tat={}", tat.the_tich_than);
    println!("DO v_than_bat={}", bat.the_tich_than);
    println!("DO so_hinh_tat={h0}");
    println!("DO so_hinh_bat={h1}");
    println!("DO hinh_moi_khop_max_bat={k1} (tat {k0})");
    println!("DO giay_dung_tat={s0:.1}");
    println!("DO giay_dung_bat={s1:.1}");
    println!("DO giay_dung_them={:.1}", s1 - s0);
    assert_eq!((tat.o.len(), bat.o.len()), (67, 67));
    assert!(k1 <= TOI_DA_HINH_MOI_KHOP);
}

type Ca = (&'static str, Vec<Phan>, Vec<(&'static str, &'static str)>);

/// Chép nguyên `ngoai_mau_cong::cac_ca` (không sửa file đó).
fn cac_ca() -> Vec<Ca> {
    let mot = |t: &'static str| vec![("", t)];
    vec![
        ("[mau] khuyu 90", vec![Khuyu(90.0)], mot("khuyu_90")),
        ("[mau] vai 90", vec![Vai(90.0)], mot("vai_90")),
        ("[mau] goi 120", vec![Goi(120.0)], mot("goi_120")),
        ("khuyu 60", vec![Khuyu(60.0)], mot("khuyu_70")),
        ("khuyu 100", vec![Khuyu(100.0)], mot("khuyu_90")),
        ("khuyu 110", vec![Khuyu(110.0)], mot("khuyu_120")),
        ("khuyu 130", vec![Khuyu(130.0)], mot("khuyu_120")),
        ("khuyu 150 (vuot mau)", vec![Khuyu(150.0)], mot("khuyu_140")),
        ("vai 60", vec![Vai(60.0)], mot("vai_90")),
        ("vai 75", vec![Vai(75.0)], mot("vai_90")),
        ("vai 120", vec![Vai(120.0)], mot("vai_150")),
        ("vai 135", vec![Vai(135.0)], mot("vai_150")),
        ("goi 60", vec![Goi(60.0)], mot("goi_120")),
        ("goi 90", vec![Goi(90.0)], mot("goi_120")),
        ("hang 45", vec![Hang(45.0)], mot("hang_90")),
        ("co ngua 20", vec![CoNgua(20.0)], mot("co_ngua_40")),
        ("co ngua 30", vec![CoNgua(30.0)], mot("co_ngua_40")),
        ("khuyu 100 + vai 60", vec![Khuyu(100.0), Vai(60.0)], vec![("lowerarm", "khuyu_90"), ("upperarm", "vai_90")]),
        ("khuyu 130 + vai 120", vec![Khuyu(130.0), Vai(120.0)], vec![("lowerarm", "khuyu_120"), ("upperarm", "vai_150")]),
        (
            "ngoi xom nua + khuyu 90",
            vec![Hang(60.0), Goi(80.0), CoChan(15.0), Khuyu(90.0)],
            vec![("lowerarm", "khuyu_90"), ("upperleg", "hang_90"), ("lowerleg", "goi_120"), ("foot", "ngoi_xom")],
        ),
    ]
}

/// Chép nguyên `ngoai_mau_cong::do_ca`: (chỉ số, đạt P) mỗi ô.
fn do_ca(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], gan: &dyn GanDa, ca: &Ca) -> Vec<(ChiSo, bool)> {
    let t = dung(nv, ca.0, &ca.1);
    let (x, tg, m) = gan_tu_the(nv, gan, phu, &t).expect("đặt tư thế");
    let s = ti_le_co(&nv.dinh);
    t.vung
        .iter()
        .map(|v| {
            let vrm = nv.khung.vrm_cua(v.xuong).map(|t| t.ten().to_lowercase()).unwrap_or_default();
            let tt = ca.2.iter().find(|(k, _)| vrm.contains(k)).expect("luật ngưỡng").1;
            let ng = nhan_mm(&nguong_o_voi(BoNen::V5, tt, "", CapCong::P), s);
            let c = do_mot_o(nv, &chuan_bi_vung(nv, v), &m, &tg, &x);
            let dat = kiem(&c, &ng).is_empty();
            (c, dat)
        })
        .collect()
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn ngoai_mau_vc() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let kq = dung_dich(&nvk, &phu, &ch_bat()).expect("chọn đích");
    let (bo, _) = sinh(&nvk, &kq.mau).expect("sinh");
    println!("DO giua_xau_vc={:?}", kq.giua_xau);
    let (tat, bat) = (lbs(&nvk), GanHinhSua::moi(lbs(&nvk), bo, &nvk));
    let bien = Bien { san_mm: 0.1, ..Bien::default() };
    let (mut te, mut tong, mut d_tat, mut d_bat) = (0, 0, 0, 0);
    for ca in cac_ca() {
        let (a, b) = (do_ca(&nvk, &phu, tat.as_ref(), &ca), do_ca(&nvk, &phu, &bat, &ca));
        for (x, y) in a.iter().zip(&b) {
            let xau = te_hon(&x.0, &y.0, &bien);
            tong += 1;
            d_tat += usize::from(x.1);
            d_bat += usize::from(y.1);
            if !xau.is_empty() {
                println!("{:<26} !! TE DI {xau:?} | {} -> {}", ca.0, dong_o(&x.0), dong_o(&y.0));
            }
            te += usize::from(!xau.is_empty());
        }
    }
    println!("DO so_o_vc={tong}");
    println!("DO dat_tat_vc={d_tat}");
    println!("DO dat_bat_vc={d_bat}");
    println!("DO so_o_te_di_vc={te}");
    assert_eq!(te, 0, "bật nguồn vc làm {te} ô tệ đi > 5 % ngoài mẫu");
}
