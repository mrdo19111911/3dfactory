//! CỔNG DA-4.2 NGOÀI MẪU (tác giả): bật hình sửa KHÔNG được làm bất kỳ chỉ số nào (lật, nếp, xuyên, lồi/lõm, bẹp,
//! giãn, cạnh max/min, V, r) của bất kỳ ô nào tệ hơn lúc tắt quá 5 % (sàn: V/r 0,001; lồi/lõm 0,1 mm; cạnh 0,005),
//! ở các tư thế NGOÀI tập mẫu (góc xen giữa, phối hợp, vượt góc mẫu) và vài tư thế mẫu — kể cả chỉ số không có
//! ngưỡng P ở ô đó. Bộ tư thế: các ca của người kiểm + ca thêm của tác giả (dựng bằng cùng `tu_the.rs` của người kiểm,
//! chỉ dùng lại, không sửa). Ngưỡng P (chỉ để đếm ô đạt) = của tư thế chuẩn gần nhất.
//! Chạy: `cargo test -p xuong-hinh-sua --release --test ngoai_mau_cong -- --ignored --nocapture --test-threads=1`.

#[path = "kiem_da_4_ngoai_mau/nap.rs"]
mod nap;
#[path = "kiem_da_4_ngoai_mau/tu_the.rs"]
mod tu_the;

use tu_the::{dung, Phan, Phan::*};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chuan_bi_vung, do_mot_o, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::{CapCong, ChiSo};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_hinh_sua::cham::{te_hon, Bien};
use xuong_hinh_sua::dich::{dung_dich, CauHinhDich};
use xuong_hinh_sua::kieu::*;
use xuong_hinh_sua::sinh::sinh;
use xuong_hinh_sua::GanHinhSua;
use xuong_phu::kieu::XuongPhu;

type Ca = (&'static str, Vec<Phan>, Vec<(&'static str, &'static str)>);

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

fn lbs(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
    g.chuan_bi(nv);
    g
}

/// (tên xương, chỉ số, trượt P) mỗi ô.
fn do_ca(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], gan: &dyn GanDa, ca: &Ca) -> Vec<(String, ChiSo, bool)> {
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
            (nv.khung.xuong[v.xuong].ten.clone(), c, dat)
        })
        .collect()
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn khong_o_nao_te_di_ngoai_mau() {
    let nv = nap::nap_nv("lbs_antonia", "antonia").expect("golden Antonia");
    let nvk = cat_nhan_vat(&xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("phụ"), CauHinhCong::default().k);
    let phu = xuong_phu::chuoi::mac_dinh();
    let t0 = std::time::Instant::now();
    let kq = dung_dich(&nvk, &phu, &CauHinhDich::default()).expect("chọn đích");
    let (bo, _) = sinh(&nvk, &kq.mau).expect("sinh");
    println!("DO giay_dung={:.1}\nDO so_hinh={}\nDO hinh_moi_khop_max={}", t0.elapsed().as_secs_f64(), bo.so_hinh(), bo.hinh_moi_khop_max());
    println!("DO giua_kiem={}\nDO giua_them={:?}\nDO giua_xau={:?}", kq.giua_kiem, kq.giua_them, kq.giua_xau);
    let (tat, bat) = (lbs(&nvk), GanHinhSua::moi(lbs(&nvk), bo, &nvk));
    let bien = Bien { san_mm: 0.1, ..Bien::default() };
    let (mut te, mut tong, mut d_tat, mut d_bat) = (0, 0, 0, 0);
    for ca in cac_ca() {
        let (a, b) = (do_ca(&nvk, &phu, tat.as_ref(), &ca), do_ca(&nvk, &phu, &bat, &ca));
        for (x, y) in a.iter().zip(&b) {
            let xau = te_hon(&x.1, &y.1, &bien);
            tong += 1;
            d_tat += usize::from(x.2);
            d_bat += usize::from(y.2);
            let (p, q) = (&x.1, &y.1);
            println!(
                "{:<26} {:<16} V {:.3}->{:.3} lat {}->{} xuy {}->{} nep {}->{} bep {}->{} loi {:.1}->{:.1} lom {:.1}->{:.1} dat {}->{} {}",
                ca.0, x.0, p.v_v0, q.v_v0, p.lat, q.lat, p.xuyen_them, q.xuyen_them, p.nep_moi, q.nep_moi, p.bep05, q.bep05, p.loi_mm, q.loi_mm, p.lom_mm, q.lom_mm, x.2, y.2,
                if xau.is_empty() { String::new() } else { format!("!! TE DI {xau:?}") }
            );
            te += usize::from(!xau.is_empty());
        }
    }
    println!("DO so_o={tong}\nDO dat_tat={d_tat}\nDO dat_bat={d_bat}\nDO so_o_te_di={te}");
    assert_eq!(te, 0, "bật hình sửa làm {te} ô tệ đi > 5 % ngoài mẫu");
}
