//! Chống lộ da (a) (VAI-2.6, Q23: ẩn, không xoá): tam giác thân bị mảnh ÔM che kín → ẩn. Không đổi topology.
//!
//! Thuật toán (ở tư thế đang xét của `than.dinh`, thường là tư thế nghỉ lúc mặc đồ):
//! 1. Mỗi mảnh áo dựng `TiaAo` (lưới băm tam giác + lưới băm cạnh biên), O(m).
//! 2. Điểm mẫu của tam giác thân: 3 đỉnh (tính MỘT lần cho mỗi đỉnh thân), 3 trung điểm cạnh, trọng tâm.
//!    Pháp tuyến tại mẫu = nội suy pháp tuyến đỉnh thân.
//! 3. Mẫu "được che" khi đoạn tia [p − kc_trong·n, p + kc_ngoai·n] cắt một tam giác áo quay mặt ra ngoài mà điểm
//!    cắt cách biên áo ≥ `le_mep` (lề an toàn: khi cử động áo trượt nhẹ ở gấu/cổ/tay không thủng thân).
//! 4. Tam giác ẩn ⇔ MỌI mẫu được che (bởi mảnh bất kỳ). O((n_đỉnh + 4·n_tam) · số ô tia đi qua).
//! 5. (Mặc định ở `thu_mat_na_an_nhieu`, tư thế nghỉ) đỉnh còn phải KÍN TẦM NHÌN (`kin_nhin`): mọi tia thử theo hướng
//!    NHÌN của dải chấm (độ cao máy quay −30°…+45° + lề; hướng dốc hơn chỉ ghi số) đều chạm áo — không đường nhìn nào qua khe cổ/gấu tới da ẩn. Đỉnh có áo lún dưới da
//!    (đoạn [p − kc_trong·n, p] cắt áo) thì da chồi ra trước áo: ẩn nó lộ áo phía sau, không thủng → bỏ qua bước này.
//! Nhiều tư thế (`thu_mat_na_an_nhieu`): giao mặt nạ các tư thế → gấu hở ra ở khớp cong không làm thủng thân.
//! Đầu vào không hữu hạn / chỉ số sai → lỗi (không che NaN).

use crate::anh_da_lo::LuoiMuon;
use crate::bam_truot::kiem_luoi;
use crate::kieu::{Manh, ThamSoAn, ThanMac, TuTheAn, Vec3};
use crate::kin_nhin::{duong_cheo, kin, kin_the_gioi, ThamSoNhin};
use crate::tia_ao::TiaAo;
use xuong_kieu::lbs::phap_tuyen;

/// Lề mép ở các tư thế (nhân với `le_mep`): khe áo–thân mở dần khi cử động.
pub const HE_SO_LE_TU_THE: f32 = 1.0;

/// Các mức nội suy nghỉ → tư thế thêm vào lúc dựng mặt nạ nhiều tư thế (mức 1 = tư thế đủ).
pub const TRUNG_GIAN: [f32; 3] = [0.25, 0.5, 0.75];

/// Mặt nạ CHE theo pháp tuyến (bước 1–4, không kín tầm nhìn): true = ẩn. Tham số mặc định; đầu vào hỏng → panic.
pub fn mat_na_an(than: &ThanMac, manh_om: &[&Manh]) -> Vec<bool> {
    thu_mat_na_an(than, manh_om, &ThamSoAn::default()).unwrap_or_else(|e| panic!("mat_na_an: {e}"))
}

/// Như `mat_na_an`, tham số tuỳ chọn; trả lỗi khi đỉnh không hữu hạn, chỉ số sai, tham số âm/không hữu hạn.
pub fn thu_mat_na_an(than: &ThanMac, manh_om: &[&Manh], ts: &ThamSoAn) -> Result<Vec<bool>, String> {
    let ao: Vec<LuoiMuon> = manh_om.iter().map(|m| (&m.dinh[..], &m.tam[..])).collect();
    mat_na_luoi((than.dinh, than.tam), &ao, ts, None)
}

/// Mặt nạ dùng khi xuất: che + kín tầm nhìn (`ThamSoNhin::default`) ở tư thế `than` (nghỉ), VÀ che ở mọi tư
/// thế `tu_the` (giao) — chống thủng khi gấu áo hở ra ở khớp cong. Mỗi tư thế phải có đúng số đỉnh thân
/// và số mảnh/số đỉnh mảnh như lúc nghỉ.
pub fn thu_mat_na_an_nhieu(than: &ThanMac, manh_om: &[&Manh], tu_the: &[TuTheAn], ts: &ThamSoAn) -> Result<Vec<bool>, String> {
    thu_mat_na_an_nhin(than, manh_om, tu_the, ts, Some(&ThamSoNhin::default()))
}

/// Như `thu_mat_na_an_nhieu`, chọn tham số kín tầm nhìn (None = chỉ che, như bản trước vòng 3).
pub fn thu_mat_na_an_nhin(
    than: &ThanMac,
    manh_om: &[&Manh],
    tu_the: &[TuTheAn],
    ts: &ThamSoAn,
    nhin: Option<&ThamSoNhin>,
) -> Result<Vec<bool>, String> {
    let ao: Vec<LuoiMuon> = manh_om.iter().map(|m| (&m.dinh[..], &m.tam[..])).collect();
    let hop_le = |tt: &TuTheAn| {
        let sai_manh = tt.manh.len() != manh_om.len() || tt.manh.iter().zip(manh_om).any(|(d, m)| d.len() != m.dinh.len());
        tt.than.len() == than.dinh.len() && !sai_manh
    };
    // Mỗi tư thế xét cả các điểm trung gian nội suy tuyến tính từ nghỉ (`TRUNG_GIAN`): khe hở giữa nghỉ và tư thế
    // đủ có thể mở ra ở giữa đường (dải kín tầm nhìn hẹp không còn lề rộng che hộ). Mọi (tư thế, mức) độc lập →
    // tính song song (2026-12-12), rồi giao và trả lỗi THEO ĐÚNG thứ tự tuần tự cũ (tư thế, rồi mức).
    let nhin_tt = nhin.filter(|n| n.dai_cao.is_some());
    let ts_tt = ThamSoAn { le_mep: ts.le_mep * HE_SO_LE_TU_THE, ..*ts };
    let muc: Vec<f32> = TRUNG_GIAN.iter().copied().chain([1.0]).collect();
    let viec: Vec<(usize, f32)> = (0..tu_the.len()).filter(|&k| hop_le(&tu_the[k])).flat_map(|k| muc.iter().map(move |&t| (k, t))).collect();
    let mot = |&(k, t): &(usize, f32)| -> Result<Vec<bool>, String> {
        let tt = &tu_the[k];
        let lerp = |nghi: &[Vec3], den: &[Vec3]| -> Vec<Vec3> { nghi.iter().zip(den).map(|(a, b)| a.lerp(*b, t)).collect() };
        let th = if t >= 1.0 { tt.than.clone() } else { lerp(than.dinh, &tt.than) };
        let dm: Vec<Vec<Vec3>> = if t >= 1.0 { tt.manh.clone() } else { manh_om.iter().zip(&tt.manh).map(|(r, d)| lerp(&r.dinh, d)).collect() };
        let ao: Vec<LuoiMuon> = dm.iter().zip(manh_om).map(|(d, r)| (&d[..], &r.tam[..])).collect();
        mat_na_luoi((&th, than.tam), &ao, &ts_tt, nhin_tt).map_err(|e| format!("tư thế {k}: {e}"))
    };
    let (an, kq) = std::thread::scope(|s| {
        let tay: Vec<_> = viec.iter().map(|v| s.spawn(move || mot(v))).collect();
        let an = mat_na_luoi((than.dinh, than.tam), &ao, ts, nhin);
        (an, tay.into_iter().map(|h| h.join().expect("luồng mặt nạ")).collect::<Vec<_>>())
    });
    let mut an = an?;
    let mut kq = kq.into_iter();
    for (k, tt) in tu_the.iter().enumerate() {
        if !hop_le(tt) {
            return Err(format!("tư thế {k}: số đỉnh thân/mảnh khác lúc nghỉ"));
        }
        for _ in &muc {
            let x = kq.next().expect("đủ việc")?;
            an.iter_mut().zip(x).for_each(|(a, b)| *a &= b);
        }
    }
    Ok(an)
}

/// Lõi: mặt nạ của lưới thân với các lưới áo; `nhin` = Some → thêm bước kín tầm nhìn.
fn mat_na_luoi(than: LuoiMuon, ao: &[LuoiMuon], ts: &ThamSoAn, nhin: Option<&ThamSoNhin>) -> Result<Vec<bool>, String> {
    let (dinh, tam) = than;
    kiem_luoi("thân", dinh, tam)?;
    for (k, m) in ao.iter().enumerate() {
        kiem_luoi(&format!("mảnh {k}"), m.0, m.1)?;
    }
    let hop_le = |x: f32| x.is_finite() && x >= 0.0;
    if !(hop_le(ts.kc_trong) && hop_le(ts.kc_ngoai) && hop_le(ts.le_mep)) {
        return Err(format!("tham số ẩn không hợp lệ: {ts:?}"));
    }
    if let Some(tn) = nhin {
        tn.kiem()?;
    }
    let tia: Vec<TiaAo> = ao.iter().filter(|m| !m.1.is_empty()).map(|m| TiaAo::dung(m.0, m.1)).collect();
    if tia.is_empty() {
        return Ok(vec![false; tam.len()]);
    }
    let mut pt = Vec::new();
    phap_tuyen(dinh, tam, &mut pt);
    let che = |p: Vec3, n: Vec3| -> bool {
        let n = n.normalize_or_zero();
        n != Vec3::ZERO && tia.iter().any(|t| t.che(p - ts.kc_trong * n, p + ts.kc_ngoai * n, ts.le_mep))
    };
    // Đỉnh thân: chỉ tính cho đỉnh có dùng trong tam giác (đỉnh lẻ không ảnh hưởng).
    let mut dung = vec![false; dinh.len()];
    for t in tam {
        for &i in t {
            dung[i as usize] = true;
        }
    }
    let mut tam_kin: Vec<bool> = vec![true; tam.len()];
    let mut dinh_che: Vec<bool> = (0..dinh.len()).map(|i| dung[i] && che(dinh[i], pt[i])).collect();
    if let Some(tn) = nhin {
        let (huong, huong_tg, dai) = (tn.huong_cuc_bo(), tn.huong_the_gioi(), 2.0 * duong_cheo(ao));
        // Thân chắn = tam giác có đỉnh không được che (chắc chắn hiện) — tập con của phần hiện cuối → bảo thủ.
        let chan: Vec<[u32; 3]> = tam.iter().filter(|t| !t.iter().all(|&i| dinh_che[i as usize])).copied().collect();
        let than_chan = (!chan.is_empty()).then(|| TiaAo::dung(dinh, &chan));
        let moi: Vec<bool> = (0..dinh.len())
            .map(|i| {
                let (p, n) = (dinh[i], pt[i].normalize_or_zero());
                dinh_che[i] && (if tn.dai_cao.is_some() {
                        kin_the_gioi(&tia, than_chan.as_ref(), p, n, &huong_tg, tn.goc_sat, dai, tn.sau_toi_da)
                    } else {
                        kin(&tia, than_chan.as_ref(), p, n, &huong, dai)
                    })
            })
            .collect();
        dinh_che = moi;
        if tn.dai_cao.is_some() {
            // Trọng tâm tam giác cũng phải kín (tia theo hướng nhìn): hai đỉnh kín chưa bảo đảm phần giữa, nhất là
            // ở mép gấu cong ở tư thế.
            for (k, t) in tam.iter().enumerate().filter(|(_, t)| t.iter().all(|&i| dinh_che[i as usize])) {
                let [a, b, c] = t.map(|i| dinh[i as usize]);
                let n = t.iter().fold(Vec3::ZERO, |s, &i| s + pt[i as usize]).normalize_or_zero();
                tam_kin[k] = kin_the_gioi(&tia, than_chan.as_ref(), (a + b + c) / 3.0, n, &huong_tg, tn.goc_sat, dai, tn.sau_toi_da);
            }
        }
    }
    Ok(tam
        .iter()
        .enumerate()
        .map(|(k, t)| {
            if !tam_kin[k] || !t.iter().all(|&i| dinh_che[i as usize]) {
                return false;
            }
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            let [na, nb, nc] = t.map(|i| pt[i as usize]);
            che((a + b) * 0.5, na + nb) && che((b + c) * 0.5, nb + nc) && che((c + a) * 0.5, nc + na)
                && che((a + b + c) / 3.0, na + nb + nc)
        })
        .collect())
}
