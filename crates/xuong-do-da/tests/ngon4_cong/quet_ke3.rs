//! Khoá quét của ứng viên vòng 2 (`ke3`): k3_cao, k3_tran, k3_khe, hinh_a / hinh_b / hinh_g (đặt hình, thiếu → 0).
use xuong_phu::ngon::ke3::CauHinhKe3;

pub fn dat(c: &mut CauHinhKe3, k: &str, v: f64) {
    let mut h = c.hinh.unwrap_or([0.0; 3]);
    match k {
        "k3_cao" => c.k_cao = v,
        "k3_tran" => c.k_tran = v,
        "k3_khe" => c.he_khe = v,
        "k_ep" => c.k_ep = v,
        "hinh_a" => h[0] = v,
        "hinh_b" => h[1] = v,
        "hinh_g" => h[2] = v,
        "hinh_cu" => { c.hinh = None; return }
        _ => panic!("khoá lạ: {k}"),
    }
    if k.starts_with("hinh_") {
        c.hinh = Some(h);
    }
}
