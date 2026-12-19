//! Proxy cho mảnh NHỎ có đỉnh trùng vị trí không hàn (VAI-3.6). `proxy::dung_proxy` trả thẳng lưới gốc khi mảnh
//! đã ≤ `toi_da` đỉnh; lưới GLB thật tách đỉnh theo đường may UV/pháp tuyến → hai mép đường may là hai đỉnh khác
//! nhau KHÔNG có cạnh nối: vải XPBD rời theo đường may (mỗi bên mô phỏng độc lập, xé ra), và đồ thị ghim không có
//! vòng kín ôm thân. Ở đây: hàn (`don_luoi`, khoá bit vị trí) → proxy = lưới đã hàn; mỗi đỉnh đẹp bám MỘT tam giác
//! proxy chứa đỉnh hàn của nó, toạ độ trọng tâm one-hot, cao 0 → `ap_proxy` dựng lại ĐÚNG từng bit ở mọi tư thế.
//! Không có đỉnh trùng / lỗi dọn / đỉnh hàn mồ côi → giữ đường cũ (`dung_proxy`). Tất định.
//! ĐÃ THỬ (2026-12-12) dựng lại lưới đều cho mảnh nhỏ không đều (tách cạnh > l rồi gộp): proxy cắt qua thân
//! (xuyên 82 mm ngay lúc nghỉ ở váy có lớp lót), giãn tệ hơn → bỏ.

use crate::don_luoi::{don_luoi, BaoCaoProxy};
use crate::kieu::{AnhXaBam, Manh, Proxy, Vec3};
use crate::proxy::dung_proxy;

/// Như `proxy::dung_proxy`, nhưng mảnh ≤ `toi_da` đỉnh có đỉnh trùng thì hàn (xem đầu tệp).
/// Ngân sách so với số đỉnh SAU HÀN (vòng 3): mảnh 5020 đỉnh gốc còn 3607 sau hàn mà vẫn bị dựng lại → proxy
/// dựng lại cắt vào thân 91 mm lúc nghỉ, lưới đẹp bám khung suy biến giãn 5,5·10⁵ %; dùng thẳng lưới hàn thì không.
pub fn dung_proxy_han(m: &Manh, toi_da: usize) -> Proxy {
    let mut bc = BaoCaoProxy::default();
    let Ok((dinh, tam, anh_xa)) = don_luoi(&m.dinh, &m.tam, &mut bc) else { return dung_proxy(m, toi_da) };
    if bc.so_dinh_trung == 0 || dinh.len() > toi_da {
        return dung_proxy(m, toi_da);
    }
    // Tam giác đầu tiên (thứ tự tam giác, rồi góc) chứa mỗi đỉnh hàn.
    let mut tg = vec![(u32::MAX, 0usize); dinh.len()];
    for (ti, t) in tam.iter().enumerate() {
        for (k, &v) in t.iter().enumerate() {
            if tg[v as usize].0 == u32::MAX {
                tg[v as usize] = (ti as u32, k);
            }
        }
    }
    if tg.iter().any(|x| x.0 == u32::MAX) {
        return dung_proxy(m, toi_da);
    }
    let mut bam = AnhXaBam::default();
    for &a in &anh_xa {
        let (ti, k) = tg[a as usize];
        let mut b = Vec3::ZERO;
        b[k] = 1.0;
        bam.tam_than.push(ti);
        bam.bary.push(b);
        bam.cao.push(0.0);
    }
    Proxy { dinh, tam, bam_dep: bam, lech_dep: Vec::new() }
}
