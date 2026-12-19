//! Đo nguồn đích "nep" (uốn góc giữ bán kính, cờ `CauHinhDich::nep`) trên Antonia + xương phụ mặc định (không ngón),
//! cổng P, k = 6 — cùng thước với `antonia.rs` / `ngoai_mau_cong.rs` / `va_cham_cong.rs`:
//! 1. `cong_p_tat_bat_nep`: ô P tại mẫu khi hình sửa cờ TẮT / BẬT, 4 ô da chạm da (háng 90° và ngồi xổm, đùi T/P)
//!    đủ mọi chỉ số, ô tệ đi > 5 % (luật `cham::te_hon`) so lưới LBS + phụ VÀ so hình sửa tắt, lệch T/P, |V thân − 1|,
//!    số hình, thời gian dựng thêm.
//! 2. `ngoai_mau_nep`: bộ ngoài mẫu của `ngoai_mau_cong.rs` (chép nguyên ca + cách đo, chỉ đổi cờ BẬT): ô tệ đi so
//!    LBS (`DO so_o_te_di_nep=`, phải 0) và so hình sửa tắt (`DO so_o_te_di_nep_vs_tat=`).
//!
//! Chạy: `cargo test -p xuong-hinh-sua --release --test nep_cong -- --ignored --nocapture --test-threads=1`.
//! Đặt `XUONG_HS_GIO=1` để in khớp đã uốn ở mỗi tư thế (dòng `NEP ...`).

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
use xuong_hinh_sua::nep::CauHinhNep;
use xuong_hinh_sua::GanHinhSua;
use xuong_phu::kieu::XuongPhu;

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

fn ch_bat() -> CauHinhDich {
    CauHinhDich { nep: Some(CauHinhNep::default()), ..CauHinhDich::default() }
}

/// Cổng P và N (nền mặc định của cổng) với hình sửa dựng MỘT lần theo `ch`; trả ((P, N), số hình, hình/khớp max, giây).
fn cong_hs(nvp: &NhanVat, phu: &[Box<dyn XuongPhu>], ch: &CauHinhDich) -> ((KetQuaCong, KetQuaCong), usize, usize, f64) {
    let luu: RefCell<Option<(BoHinhSua, f64)>> = RefCell::new(None);
    let tao = |nvk: &NhanVat| -> Box<dyn GanDa> {
        if luu.borrow().is_none() {
            let t = std::time::Instant::now();
            let kq = dung_dich(nvk, phu, ch).expect("chọn đích");
            println!("giua_xau {:?} | chon_nep {:?}", kq.giua_xau, kq.chon.iter().filter(|c| c.cach.starts_with("nep")).map(|c| format!("{} {} {}", c.tu_the, c.vung, c.cach)).collect::<Vec<_>>());
            let (bo, _) = sinh(nvk, &kq.mau).expect("sinh hình");
            *luu.borrow_mut() = Some((bo, t.elapsed().as_secs_f64()));
        }
        Box::new(GanHinhSua::moi(lbs(nvk), luu.borrow().as_ref().unwrap().0.clone(), nvk))
    };
    let p = chay_cong_k(nvp, &tao, phu, CapCong::P, &CauHinhCong::default());
    let n = chay_cong_k(nvp, &tao, phu, CapCong::N, &CauHinhCong::default());
    let (bo, giay) = luu.into_inner().unwrap();
    ((p, n), bo.so_hinh(), bo.hinh_moi_khop_max(), giay)
}

/// So N: số ô đạt, ô đạt → trượt, toàn cục trượt gì.
fn so_n(ten: &str, tat: &KetQuaCong, bat: &KetQuaCong) {
    let roi: Vec<String> = tat.o.iter().zip(&bat.o).filter(|(a, b)| a.truot.is_empty() && !b.truot.is_empty()).map(|(_, b)| format!("{} {} {:?}", b.tu_the, b.vung, b.truot)).collect();
    println!("DO n_{ten}: o_dat {} -> {} | dat->truot {} {:?} | chung tat {:?} bat {:?} | v_than {} -> {}", dem(tat), dem(bat), roi.len(), roi, tat.chung.truot, bat.chung.truot, tat.the_tich_than, bat.the_tich_than);
}

fn dem(k: &KetQuaCong) -> usize {
    k.o.iter().filter(|o| o.truot.is_empty()).count()
}

/// Ô thứ i có tên xương VRM chứa "UpperLeg" ở tư thế háng 90 / ngồi xổm (4 ô da chạm da).
fn la_o_cham(nv: &NhanVat, tu_the: &str, vung: &str) -> bool {
    (tu_the == "hang_90" || tu_the == "ngoi_xom") && nv.khung.vi_tri(vung).and_then(|i| nv.khung.vrm_cua(i)).is_some_and(|t| t.ten().contains("UpperLeg"))
}

fn dong_o(c: &ChiSo) -> String {
    format!(
        "V {:.4} r {:.3} lat {} xuy {} bep {} nep {} gian2 {} canh {:.2}/{:.2} loi {:.2} lom {:.2}",
        c.v_v0, c.r_r0, c.lat, c.xuyen_them, c.bep05, c.nep_moi, c.gian2, c.canh_min, c.canh_max, c.loi_mm, c.lom_mm
    )
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn cong_p_tat_bat_nep() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("xương phụ mặc định");
    let phu = xuong_phu::chuoi::mac_dinh();
    assert_eq!(CauHinhDich::default().nep, None, "cờ nep phải mặc định TẮT");
    let goc = chay_cong_k(&nvp, &lbs, &phu, CapCong::P, &CauHinhCong::default());
    let ((tat, tat_n), h0, k0, s0) = cong_hs(&nvp, &phu, &CauHinhDich::default());
    let ((bat, bat_n), h1, k1, s1) = cong_hs(&nvp, &phu, &ch_bat());
    so_n("bat_chan_p", &tat_n, &bat_n);
    // mức chặt: chặn ứng viên nep theo ngưỡng N của V thân
    let ch_n = CauHinhDich { nep: Some(CauHinhNep { cap_v_than: CapCong::N, ..CauHinhNep::default() }), ..CauHinhDich::default() };
    let ((bat2, bat2_n), _, _, s2) = cong_hs(&nvp, &phu, &ch_n);
    so_n("bat_chan_n", &tat_n, &bat2_n);
    println!("DO p_bat_chan_n={} v_than {} giay {s2:.1} o_cham {:?}", dem(&bat2), bat2.the_tich_than,
        bat2.o.iter().filter(|o| la_o_cham(&nvp, &o.tu_the, &o.vung)).map(|o| format!("{} {} {}", o.tu_the, o.vung, if o.truot.is_empty() { "DAT" } else { "TRUOT" })).collect::<Vec<_>>());
    println!("DO nguong_n_v_than={:?}", tat_n.chung.nguong.the_tich_than);
    let bien = Bien::default();
    let (mut te_bat, mut te_tat, mut cham_dat) = (0, 0, 0);
    for ((g, a), b) in goc.o.iter().zip(&tat.o).zip(&bat.o) {
        let (xau, xau_t) = (te_hon(&g.chi_so, &b.chi_so, &bien), te_hon(&a.chi_so, &b.chi_so, &bien));
        te_bat += usize::from(!xau.is_empty());
        te_tat += usize::from(!xau_t.is_empty());
        if !xau.is_empty() || !xau_t.is_empty() {
            println!("te_di {} {} so_lbs {:?} so_tat {:?}", b.tu_the, b.vung, xau, xau_t);
        }
        if la_o_cham(&nvp, &a.tu_the, &a.vung) {
            cham_dat += usize::from(b.truot.is_empty());
            println!("o_cham {} {}\n  lbs {} truot {:?}\n  tat {} truot {:?}\n  bat {} truot {:?}", a.tu_the, a.vung, dong_o(&g.chi_so), g.truot, dong_o(&a.chi_so), a.truot, dong_o(&b.chi_so), b.truot);
        }
    }
    for o in bat.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("con truot {} {} {:?}", o.tu_the, o.vung, o.truot);
    }
    println!("DO so_o_p_lbs={}", dem(&goc));
    println!("DO so_o_p_tat={}", dem(&tat));
    println!("DO so_o_p_bat={}", dem(&bat));
    println!("DO o_cham_dat_bat={cham_dat}");
    println!("DO so_o_te_di_trong_mau_nep={te_bat}");
    println!("DO so_o_te_di_trong_mau_nep_vs_tat={te_tat}");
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
fn ngoai_mau_nep() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let t0 = std::time::Instant::now();
    let kq = dung_dich(&nvk, &phu, &ch_bat()).expect("chọn đích");
    let (bo, _) = sinh(&nvk, &kq.mau).expect("sinh");
    let s_bat = t0.elapsed().as_secs_f64();
    let kq0 = dung_dich(&nvk, &phu, &CauHinhDich::default()).expect("chọn đích tắt");
    let (bo0, _) = sinh(&nvk, &kq0.mau).expect("sinh tắt");
    println!("DO giua_xau_nep={:?}", kq.giua_xau);
    println!("DO chon_nep={:?}", kq.chon.iter().filter(|c| c.cach.starts_with("nep")).map(|c| format!("{} {} {}", c.tu_the, c.vung, c.cach)).collect::<Vec<_>>());
    let (lbs0, hs0, bat) = (lbs(&nvk), GanHinhSua::moi(lbs(&nvk), bo0, &nvk), GanHinhSua::moi(lbs(&nvk), bo, &nvk));
    let bien = Bien { san_mm: 0.1, ..Bien::default() };
    let (mut te, mut te_t, mut tong, mut d_lbs, mut d_tat, mut d_bat) = (0, 0, 0, 0, 0, 0);
    for ca in cac_ca() {
        let (a, h, b) = (do_ca(&nvk, &phu, lbs0.as_ref(), &ca), do_ca(&nvk, &phu, &hs0, &ca), do_ca(&nvk, &phu, &bat, &ca));
        for ((x, z), y) in a.iter().zip(&h).zip(&b) {
            let (xau, xau_t) = (te_hon(&x.0, &y.0, &bien), te_hon(&z.0, &y.0, &bien));
            tong += 1;
            d_lbs += usize::from(x.1);
            d_tat += usize::from(z.1);
            d_bat += usize::from(y.1);
            if !xau.is_empty() || !xau_t.is_empty() {
                println!("{:<26} !! TE DI so_lbs {xau:?} so_tat {xau_t:?} | {} -> {}", ca.0, dong_o(&z.0), dong_o(&y.0));
            }
            te += usize::from(!xau.is_empty());
            te_t += usize::from(!xau_t.is_empty());
        }
    }
    println!("DO so_o_nep={tong}");
    println!("DO dat_lbs_nep={d_lbs}");
    println!("DO dat_tat_nep={d_tat}");
    println!("DO dat_bat_nep={d_bat}");
    println!("DO so_o_te_di_nep={te}");
    println!("DO so_o_te_di_nep_vs_tat={te_t}");
    println!("DO giay_dung_bat_ngoai_mau={s_bat:.1}");
    assert_eq!(te, 0, "bật nguồn nep làm {te} ô tệ đi > 5 % ngoài mẫu");
}
