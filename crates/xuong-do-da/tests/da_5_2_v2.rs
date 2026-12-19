//! DA-5.2 vòng 2: bảng số ô đạt cổng P (trên 67 ô) cho 4 tổ hợp, KHÔNG đổi ngưỡng/cách chấm.
//!  A = mặc định (LBS + phụ #14)            — phải ra 24/67 (khẳng định bài đo đúng);
//!  B = A + xương ngón (`CauHinhNgon::KHUYEN_DUNG`);
//!  C = A + hình sửa (DA-4.2, crate `xuong-hinh-sua`) — CHƯA nối, xem `ap_hinh_sua`;
//!  D = B + hình sửa.
//! Chạy: `cargo test -p xuong-do-da --release --test da_5_2_v2 -- --include-ignored --nocapture --test-threads=1`.
//! In: bảng, ô trượt kèm chỉ số trượt, và dòng máy đọc `DO ty_le_o_p_<A|B|C|D>=<%>` (+ `DO so_o_p_<..>=<số ô>`).

mod chung_cong;

use chung_cong::{antonia, lbs, so_o_dat};
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::NhanVat;
use xuong_phu::cau_hinh::them_mac_dinh;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

/// Cổng `cap` trên `nv` (đã có xương phụ), LBS, bộ phụ mặc định, `CauHinhCong::default()` (nền v5) — như `cong_da_99`.
fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong::default())
}

/// CHỖ NỐI HÌNH SỬA (DA-4.2). TODO khi `xuong-hinh-sua` xong:
///  1. thêm `xuong-hinh-sua = { path = "../xuong-hinh-sua", optional = true }` và `[features] hinh_sua = ["dep:xuong-hinh-sua"]`
///     vào `crates/xuong-do-da/Cargo.toml` (hoặc bỏ optional, bỏ cfg);
///  2. thay thân hàm bên dưới: nhận `nv` (đã có xương phụ/ngón) và trả kết quả cổng P khi gắn bằng LBS + hình sửa
///     (hoặc bọc `gan` thành `GanDa` có hình sửa rồi gọi `chay_cong_k` với bọc đó thay cho `&lbs`).
///  Trả `None` = chưa nối → bảng in "CHUA_NOI" cho C/D, không giả số.
#[cfg(feature = "hinh_sua")]
fn ap_hinh_sua(_nv: &NhanVat) -> Option<KetQuaCong> {
    None // TODO: nối xuong_hinh_sua tại đây.
}
#[cfg(not(feature = "hinh_sua"))]
fn ap_hinh_sua(_nv: &NhanVat) -> Option<KetQuaCong> {
    None
}

/// Số đo / ngưỡng của các chỉ số trượt của một ô (để in lý do).
fn ly_do(o: &KetQuaTuThe) -> String {
    let (c, n) = (&o.chi_so, &o.nguong);
    o.truot.iter().map(|t| match t.as_str() {
        "v_min" => format!("V {:.3} (≥ {:?})", c.v_v0, n.v_min),
        "v_max" => format!("V {:.3} (≤ {:?})", c.v_v0, n.v_max),
        "lat" => format!("lật {} (≤ {:?})", c.lat, n.lat_max),
        "xuyen" => format!("xuyên {} (≤ {:?})", c.xuyen_them, n.xuyen_max),
        "bep05" => format!("bẹp {} (≤ {:?})", c.bep05, n.bep05_max),
        "canh_max" => format!("cạnhmax {:.2} (≤ {:?})", c.canh_max, n.canh_max_max),
        "canh_min" => format!("cạnhmin {:.2} (≥ {:?})", c.canh_min, n.canh_min_min),
        "loi" => format!("lồi {:.2} mm (≤ {:?})", c.loi_mm, n.loi_max_mm),
        x => x.to_string(),
    }).collect::<Vec<_>>().join("; ")
}

/// In một dòng tổ hợp: số ô đạt, ô trượt kèm lý do, dòng máy đọc.
fn in_to_hop(ten: &str, mo_ta: &str, p: Option<&KetQuaCong>) {
    let Some(p) = p else {
        println!("[{ten}] {mo_ta}: CHUA_NOI (chờ DA-4.2)");
        println!("DO ty_le_o_p_{ten}=CHUA_NOI");
        return;
    };
    let dat = so_o_dat(p, None);
    let tong = p.o.len();
    let pt = 100.0 * dat as f64 / tong.max(1) as f64;
    println!("[{ten}] {mo_ta}: P {dat}/{tong} ô = {pt:.2} % (cổng ≥ 90 %: {}); toàn cục trượt {:?}, lệch T/P {:.3} mm",
             if pt >= 90.0 { "ĐẠT" } else { "TRƯỢT" }, p.chung.truot, p.lech_trai_phai_mm);
    for o in p.o.iter().filter(|o| !o.truot.is_empty()) {
        println!("  TRUOT[{ten}] {} {} | {}", o.tu_the, o.vung, ly_do(o));
    }
    println!("DO so_o_p_{ten}={dat}");
    println!("DO ty_le_o_p_{ten}={pt:.2}");
}

fn thoi_diem() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("unix {s}")
}

/// A (khẳng định 24/67) + B (ngón) + C/D (hình sửa, nếu đã nối). Một test để dùng chung nhân vật đã dựng.
#[test]
#[ignore = "nặng: --release -- --include-ignored --nocapture"]
fn bang_a_b_c_d() {
    println!("THOI_DIEM_DO {}", thoi_diem());
    let a_nv = them_mac_dinh(&antonia()).expect("dựng xương phụ mặc định");
    let pa = chay(&a_nv, CapCong::P);
    in_to_hop("A", "mặc định LBS + phụ #14", Some(&pa));
    assert_eq!((so_o_dat(&pa, None), pa.o.len()), (24, 67), "bài đo A lệch số đã chốt 24/67");

    let b_nv = them_vao(&a_nv, &CauHinhNgon::KHUYEN_DUNG).expect("bật xương ngón");
    let pb = chay(&b_nv, CapCong::P);
    println!("xương: A {} → B {}", a_nv.khung.so_xuong(), b_nv.khung.so_xuong());
    in_to_hop("B", "A + xương ngón KHUYEN_DUNG", Some(&pb));
    let nam = |k: &KetQuaCong| (so_o_dat(k, Some("nam_tay")), k.o.iter().filter(|o| o.tu_the == "nam_tay").count());
    println!("nắm tay P: A {:?} → B {:?}", nam(&pa), nam(&pb));

    let pc = ap_hinh_sua(&a_nv);
    in_to_hop("C", "A + hình sửa", pc.as_ref());
    let pd = ap_hinh_sua(&b_nv);
    in_to_hop("D", "B + hình sửa", pd.as_ref());
}
