//! DA-2.8: nới vùng trộn của múi (`xuong_phu::vung_tron`) đo qua cổng (Antonia + xương phụ, LBS, cắt k = 6).
//! Tiêu chuẩn (02_da.md): khuỷu 120° lồi ≤ +8 mm, V ≥ 0,95, nếp mới ≤ 15; gối 120° giãn>2 ≤ 15 — cả hai bên.
//! Chạy: `cargo test -p xuong-do-da --release --test vung_tron_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, chay_phu as chay, so_o_dat};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;
use xuong_phu::vung_tron::{noi_tat_ca, noi_tat_ca_voi, CauHinhNoi, HE_SO_NOI};

fn o<'a>(kq: &'a KetQuaCong, tu_the: &str) -> Vec<&'a ChiSo> {
    kq.o.iter().filter(|o| o.tu_the == tu_the).map(|o| &o.chi_so).collect()
}

fn so_dat(kq: &KetQuaCong) -> usize {
    so_o_dat(kq, None)
}

fn in_bang(ten: &str, kq: &KetQuaCong) {
    println!("{ten}: P đạt {}/{}", so_dat(kq), kq.o.len());
    for t in ["khuyu_70", "khuyu_90", "khuyu_120", "khuyu_140", "goi_120"] {
        for (b, x) in ["T", "P"].iter().zip(o(kq, t)) {
            println!("  {t} {b}: V {:.4} lồi {:.2} nếp {} giãn2 {} bẹp {} lật {} xuyên {} cạnh max {:.3}", x.v_v0, x.loi_mm,
                     x.nep_moi, x.gian2, x.bep05, x.lat, x.xuyen_them, x.canh_max);
        }
    }
}

fn co_phu() -> NhanVat {
    chung_cong::co_phu(&antonia())
}

/// Tắt (he_so = 0 / cấu hình mặc định) = y nguyên nhân vật có phụ (từng bit, kể cả ghi chú) ⇒ cổng N như nền
/// (67/67, `nen_cong`).
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn tat_la_y_nguyen() {
    let nvp = co_phu();
    assert_eq!(noi_tat_ca(&nvp, 0.0).unwrap(), nvp);
    assert_eq!(noi_tat_ca_voi(&nvp, &CauHinhNoi::default()).unwrap(), nvp);
}

/// Bật `HE_SO_NOI`: đạt 4 tiêu chuẩn DA-2.8 ở cả hai bên; cổng P không mất ô nào đã đạt. In bảng trước/sau và các
/// ô trượt cổng N (chỉ số xấu đi so với nền).
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn dat_tieu_chuan_da_2_8() {
    let nvp = co_phu();
    let truoc = chay(&nvp, CapCong::P);
    in_bang("trước", &truoc);
    let t = std::time::Instant::now();
    let nvn = noi_tat_ca(&nvp, HE_SO_NOI).unwrap();
    let dt = t.elapsed().as_secs_f32();
    let sau = chay(&nvn, CapCong::P);
    in_bang(&format!("nới {HE_SO_NOI} ({} → {} xương, {dt:.2} s)", nvp.khung.so_xuong(), nvn.khung.so_xuong()), &sau);
    let doi: Vec<String> = sau.o.iter().zip(&truoc.o).filter(|(a, b)| a.truot.is_empty() != b.truot.is_empty())
        .map(|(a, _)| format!("{} {} {}", a.tu_the, a.vung, if a.truot.is_empty() { "+đạt" } else { "−trượt" })).collect();
    println!("  P đổi: {doi:?}");
    let n = chay(&nvn, CapCong::N);
    let tn: Vec<String> = n.o.iter().filter(|o| !o.truot.is_empty()).map(|o| format!("{} {} {:?}", o.tu_the, o.vung, o.truot)).collect();
    println!("  N trượt {} ô: {tn:?}; toàn cục {:?}", tn.len(), n.chung.truot);
    for k in o(&sau, "khuyu_120") {
        assert!(k.loi_mm <= 8.0 && k.v_v0 >= 0.95 && k.nep_moi <= 15, "khuỷu 120°: {k:?}");
    }
    for g in o(&sau, "goi_120") {
        assert!(g.gian2 <= 15, "gối 120°: {g:?}");
    }
    assert!(doi.iter().all(|d| d.ends_with("+đạt")), "mất ô P: {doi:?}");
}
