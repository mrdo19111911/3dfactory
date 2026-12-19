//! DA-99.1: số đo cho cổng `xuong/kiem/cong/da.toml` — in dòng `DO <ten>=<số>` để `xuong-kiem` chấm theo ngưỡng.
//! Test KHÔNG tự assert ngưỡng (ngưỡng nằm ở file cổng), chỉ đo và in. Cấu hình = mặc định đã chốt (DA-5.2):
//! LBS + xương phụ mặc định (`them_mac_dinh`; từ đợt 13 = #14 + #18 + #16, 206 xương), tư thế cổng (đợt 13: `nam_tay` mới),
//! cắt k = 6, nền N v6 (`chung_cong::ch_cong`; ô P không phụ thuộc nền).
//! Chạy: `cargo test -p xuong-do-da --release --test cong_da_99 -- --ignored --nocapture --exact <tên_test>`.

mod chung_cong;

use chung_cong::{antonia, ch_cong, lbs, so_o_dat};
use xuong_do_da::cong::chay_cong_k;
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::them_mac_dinh;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

/// Cổng `cap` trên `nv` (đã có xương phụ), LBS, bộ tính phụ mặc định, cấu hình cổng mặc định (nền v6).
fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &ch_cong())
}

/// DA-5.2: tỉ lệ ô (tư thế × vùng) đạt cổng P của cấu hình mặc định, %. Tiêu chuẩn mục: ≥ 90.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn do_ty_le_o_p_mac_dinh() {
    let nv = them_mac_dinh(&antonia()).expect("dựng xương phụ mặc định");
    let n = chay(&nv, CapCong::N);
    println!("N mặc định: {}/{} ô, dat = {}, toàn cục trượt {:?}", so_o_dat(&n, None), n.o.len(), n.dat, n.chung.truot);
    let p = chay(&nv, CapCong::P);
    let dat = so_o_dat(&p, None);
    println!("P mặc định ({} xương): {dat}/{} ô; toàn cục trượt {:?}", nv.khung.so_xuong(), p.o.len(), p.chung.truot);
    println!("DO ty_le_o_p={:.2}", 100.0 * dat as f64 / p.o.len().max(1) as f64);
}

/// DA-2.10: số ô nắm tay TRƯỢT cổng P khi BẬT xương sửa đốt ngón (`CauHinhNgon::KHUYEN_DUNG`) trên cấu hình mặc
/// định. Tiêu chuẩn mục "nắm tay đạt cổng P" ⇔ thiếu = 0. In thêm số lúc tắt (mặc định) để đối chiếu.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn do_nam_tay_p_bat_ngon() {
    let nvp = them_mac_dinh(&antonia()).expect("dựng xương phụ mặc định");
    let tat = chay(&nvp, CapCong::P);
    let nvn = them_vao(&nvp, &CauHinhNgon::KHUYEN_DUNG).expect("bật xương sửa đốt ngón");
    let bat = chay(&nvn, CapCong::P);
    let tong = bat.o.iter().filter(|o| o.tu_the == "nam_tay").count();
    let (d0, d1) = (so_o_dat(&tat, Some("nam_tay")), so_o_dat(&bat, Some("nam_tay")));
    println!("nắm tay P: tắt ngón {d0}/{tong}, bật ngón {d1}/{tong} ({} → {} xương)", nvp.khung.so_xuong(),
             nvn.khung.so_xuong());
    println!("DO nam_tay_o_p_thieu={}", tong - d1);
}
