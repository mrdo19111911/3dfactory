//! Mặc bộ đồ lên thân ở dáng nghỉ (app và test `tests/chung_that/phien.rs::vua_bo` dùng chung đường này):
//! co theo chiều cao + dời cứng CẢ BỘ (`can_cung`) → phân loại mảnh → dời giày về bàn chân (`can_giay`) → dời cứng theo
//! cụm mảnh ôm lệch cứng (`dat_manh_lech`) → lọc mảnh hỏng (mảnh bị loại → in "BỘ CHƯA MẶC ĐỦ") → vừa dáng (đẩy áo khỏi thân, `tu_the` bật) (chạy trên bản HÀN đỉnh trùng chỗ của lưới vào, `han_trung`). Căn trước phân loại vì mảnh lệch cả khối bị xếp Rong/Cung và
//! vừa dáng không bao giờ kéo Rong/Cung vào (`ke_hoach/bao_cao/chan_doan_lech_ao_2026-12-15.md`). Mọi độ dời in ra
//! stderr (không dời im lặng).

use crate::can_cung::can_ca_bo;
use crate::can_giay::can_giay;
use crate::chuyen_trong_so::thu_chuyen_trong_so;
use crate::dat_manh_lech::dat_lai_manh_lech;
use crate::han_trung::{chi_so_sot, dong_bo_da, han_manh, nhom_trung};
use crate::lech_cung::SAU_DOI_MAX;
use crate::kiem_dau_vao::loc_manh_hong;
use crate::kieu::{BoDo, LoaiManh, Manh, ThanMac, TruongKc, Vec3};
use crate::manh_nho::thanh_phan_tam;
use crate::nap_bit::bo_nap;
use crate::phan_loai_manh::phan_loai_bo;
use crate::theo_dang::do_doi;
use crate::thu_tu_lop::{da_theo_lop, suy_thu_tu, xep_lop, ThuTuLop};
use crate::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};
use xuong_va_cham::han_dinh::han_dinh;
use xuong_va_cham::kc_hop::KcHop;

/// `bo` đã nạp, `than` + `kc` = thân ở dáng nghỉ và trường khoảng cách của nó, `cao` = cao người mặc gốc (mét, nếu biết).
/// Trả (bộ đã vừa dáng, danh sách (tên mảnh, độ lệch) của mảnh hỏng bị loại).
pub fn mac_nghi(bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>) {
    let (bo, hong, _) = mac_nghi_lop(bo, than, kc, cao);
    (bo, hong)
}

/// Như `mac_nghi`, trả thêm thứ tự lớp của các mảnh còn lại.
fn mac_nghi_lop(mut bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>, ThuTuLop) {
    // Nhóm đỉnh trùng chỗ ở lưới VÀO (theo CHỈ SỐ mảnh, không theo tên: hai mảnh có thể trùng tên), đồng bộ ở cuối (`han_trung`).
    let mut trung: Vec<Vec<Vec<u32>>> = bo.manh.iter().map(|m| nhom_trung(&m.dinh)).collect();
    let san = than.dinh.iter().filter(|p| p.is_finite()).map(|p| p.y).fold(f32::INFINITY, f32::min);
    let c = can_ca_bo(&mut bo, ti_le_cao(than, cao), san, kc);
    eprintln!(
        "CĂN CỨNG [{}]: co {:.4}, dời cả bộ ({:.1}, {:.1}, {:.1}) cm{}",
        bo.ten, c.ti_le, c.doi.x * 100.0, c.doi.y * 100.0, c.doi.z * 100.0, if c.khoa_y { ", khoá y (chạm sàn)" } else { "" }
    );
    for ten in &c.giu {
        eprintln!("CĂN CỨNG [{}] mảnh '{ten}': giữ nguyên chỗ (gần thân hơn khi không dời)", bo.ten);
    }
    phan_loai_bo(&mut bo, than, kc, &[]);
    for (ten, n, d) in can_giay(&mut bo, than.dinh) {
        eprintln!("CĂN GIÀY [{}] {ten} ({n} đỉnh): dời ({:.1}, {:.1}, {:.1}) cm về bàn chân", bo.ten, d.x * 100.0, d.y * 100.0, d.z * 100.0);
    }
    // Mảnh ôm lệch cứng (đặt cạnh thân trong tệp) được dời cứng theo cụm về thân trước khi lọc (`dat_manh_lech`).
    for c in dat_lai_manh_lech(&mut bo, than.dinh, kc) {
        eprintln!(
            "ĐẶT LẠI [{}] {:?}: dời ({:.1}, {:.1}, {:.1}) cm, trung vị |kc| {:.1} → {:.1} cm (nhận khi < {:.0} cm): {}",
            bo.ten, c.ten, c.doi.x * 100.0, c.doi.y * 100.0, c.doi.z * 100.0, c.truoc * 100.0, c.sau * 100.0, SAU_DOI_MAX * 100.0,
            if c.nhan { "NHẬN" } else { "KHÔNG NHẬN, giữ chỗ cũ" }
        );
    }
    // Kiểm đầu vào (một chỗ duy nhất): mảnh ôm không nằm trên thân bị loại + báo, không vừa dáng/mô phỏng. Đã co ở trên.
    let bo_truoc_loc_dinh: usize = bo.manh.iter().map(|m| m.dinh.len()).sum();
    let (bo_loc, manh_hong) = loc_manh_hong(&bo, kc, 1.0);
    let giu = chi_so_sot(&bo.manh, &bo_loc.manh); // mảnh còn lại k ↔ mảnh vào giu[k]
    let mut bo = bo_loc;
    if !manh_hong.is_empty() {
        let mat: usize = bo_truoc_loc_dinh - bo.manh.iter().map(|m| m.dinh.len()).sum::<usize>();
        eprintln!("BỘ CHƯA MẶC ĐỦ [{}]: loại {} mảnh, mất {mat}/{bo_truoc_loc_dinh} đỉnh: {:?}", bo.ten, manh_hong.len(), manh_hong);
    }
    for (m, &g) in bo.manh.iter_mut().zip(&giu) {
        let n = bo_nap(m, &mut trung[g], kc);
        if n > 0 {
            eprintln!("BỎ NẮP BỊT [{}] mảnh '{}': {n} tam giác xuyên ngang thân", bo.ten, m.ten);
        }
    }
    // Vừa dáng trên bản HÀN (mỗi nhóm đỉnh trùng một đỉnh) rồi trả vị trí về mọi đỉnh của mảnh gốc.
    let mut han = bo.clone();
    let mut anh_xa = Vec::with_capacity(bo.manh.len());
    for (m, &g) in han.manh.iter_mut().zip(&giu) {
        let (h, ax) = han_manh(m, &trung[g]);
        *m = h;
        anh_xa.push(ax);
    }
    // Vừa dáng có theo lớp, rồi xếp lại thứ tự lớp (`thu_tu_lop`).
    let lop = suy_thu_tu(&han.manh, kc);
    vua_theo_lop(&mut han, &lop, than, kc);
    xep_lop(&mut han.manh, &lop, (than.dinh, than.tam), kc);
    let mut moi = bo;
    for ((m, h), ax) in moi.manh.iter_mut().zip(&han.manh).zip(&anh_xa) {
        m.dinh = ax.iter().map(|&k| h.dinh[k as usize]).collect();
    }
    (moi, manh_hong, lop)
}

/// Tam giác của thân để mặc đồ lên: bỏ các khối rời ôm sát bên NGOÀI khối có diện tích lớn nhất (trung vị khoảng cách
/// trong 0..`SAU_DOI_MAX`).
/// Thân mở từ GLB có thể kèm đồ lót ngay trong lưới: đó là vải hở hai đầu, `KcHop` bịt lỗ rồi coi là khối đặc nên đẩy rách áo.
pub fn than_tran(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let (d, _, ma) = han_dinh(dinh, tam, 1e-6);
    let han: Vec<[u32; 3]> = tam.iter().map(|t| t.map(|i| ma[i as usize])).collect();
    let (khoi, so) = thanh_phan_tam(d.len(), &han);
    let mut nhom = vec![Vec::new(); so];
    han.iter().zip(&khoi).for_each(|(t, &c)| nhom[c as usize].push(*t));
    let dien = |c: usize| nhom[c].iter().map(|t| { let [a, b, c] = t.map(|i| d[i as usize]); (b - a).cross(c - a).length() }).sum::<f32>();
    let Some((_, lon)) = (0..so).map(|c| (dien(c), c)).max_by(|a, b| a.0.total_cmp(&b.0)) else { return Vec::new() };
    let kc = KcHop::moi(&d, &nhom[lon], 1e-6);
    let om = |c: usize| {
        let mut x: Vec<f32> = nhom[c].iter().map(|t| kc.kc(t.iter().map(|&i| d[i as usize]).sum::<Vec3>() / 3.0).0).collect();
        x.sort_unstable_by(f32::total_cmp);
        (0.0..SAU_DOI_MAX).contains(&x[x.len() / 2])
    };
    let bo: Vec<bool> = (0..so).map(|c| c != lon && om(c)).collect();
    tam.iter().zip(&khoi).filter(|(_, &c)| !bo[c as usize]).map(|(t, _)| *t).collect()
}

/// Mảnh rách khi `do_rach` quá mốc này. Đo (test `do_moc_rach`, bộ công sở): lành trên 4 thân ≤ 3,67; rách vì trường khoảng
/// cách sai ≥ 7,33 → lấy giữa.
pub const RACH: f32 = 5.0;

/// Độ rách từng mảnh sau khi mặc: 1 % cạnh giãn nhất giãn hơn cạnh giữa bao nhiêu lần (so với mảnh gốc, không phụ thuộc cỡ).
/// Mảnh đổi số đỉnh khi mặc (bị bỏ nắp) không so được nên không có trong kết quả.
pub fn do_rach(goc: &BoDo, moi: &BoDo) -> Vec<(String, f32)> {
    let mot = |m: &Manh| {
        let g = goc.manh.iter().find(|g| g.ten == m.ten && g.dinh.len() == m.dinh.len())?;
        let dai = |d: &[Vec3], t: &[u32; 3], k: usize| d[t[k] as usize].distance(d[t[(k + 1) % 3] as usize]);
        let canh = m.tam.iter().flat_map(|t| (0..3).map(move |k| (dai(&m.dinh, t, k), dai(&g.dinh, t, k))));
        let mut x: Vec<f32> = canh.filter(|c| c.1 > 1e-5).map(|c| c.0 / c.1).collect();
        x.sort_unstable_by(f32::total_cmp);
        Some((m.ten.clone(), x.get(x.len() * 99 / 100)? / x[x.len() / 2]))
    };
    moi.manh.iter().filter_map(mot).collect()
}

/// Vừa dáng các mảnh nằm thẳng trên da trước; mảnh khoác ngoài lớp áo khác (`ThuTuLop::khoac`) đi theo độ dời của các lớp
/// trong nó rồi chỉ nở (như mảnh rộng), không tự bóp về sát da.
fn vua_theo_lop(han: &mut BoDo, lop: &ThuTuLop, than: &ThanMac, kc: &dyn TruongKc) {
    let khoac = |i: usize| lop.khoac[i] && han.manh[i].loai != LoaiManh::Cung;
    let (ngoai, trong): (Vec<usize>, Vec<usize>) = lop.thu_tu.iter().partition(|&&i| khoac(i));
    let goc = han.clone();
    let vua = |han: &mut BoDo, cs: &[usize]| {
        let bo = BoDo { manh: cs.iter().map(|&i| han.manh[i].clone()).collect(), ..goc.clone() };
        let (bo, _) = vua_dang_do(&bo, than, kc, &ThamSoVua { tu_the: true, ..Default::default() });
        cs.iter().zip(bo.manh).for_each(|(&i, m)| han.manh[i].dinh = m.dinh);
    };
    vua(han, &trong);
    for i in ngoai {
        let dinh = |b: &BoDo| lop.trong[i].iter().flat_map(|&j| b.manh[j].dinh.clone()).collect::<Vec<_>>();
        let (cu, moi) = (dinh(&goc), dinh(han));
        han.manh[i].dinh.iter_mut().for_each(|p| *p += do_doi(*p, &cu, &moi));
        han.manh[i].loai = LoaiManh::Rong;
        vua(han, &[i]);
    }
}

/// Như `mac_nghi` rồi gắn `manh.da = Some(..)` cho MỌI mảnh (chuyển trọng số từ da thân, tham số mặc định của
/// `thu_chuyen_trong_so`, trên lưới đã vừa dáng). Mảnh chuyển lỗi → `da = None` + in tên mảnh ra stderr, không panic.
/// Tách khỏi `mac_nghi` để các đường cũ (test chung_that…) không tốn thời gian chuyển trọng số.
pub fn mac_nghi_co_da(bo: BoDo, than: &ThanMac, kc: &dyn TruongKc, cao: Option<f32>) -> (BoDo, Vec<(String, f32)>) {
    let (mut moi, hong, lop) = mac_nghi_lop(bo, than, kc, cao);
    for m in &mut moi.manh {
        m.da = match thu_chuyen_trong_so(m, than) {
            Ok(k) => {
                let mut da = k.da;
                dong_bo_da(&mut da, &nhom_trung(&m.dinh), m.dinh.len());
                Some(da)
            }
            Err(e) => {
                eprintln!("MẶC NGHỈ CÓ DA [{}] mảnh '{}': chuyển trọng số lỗi ({e}) → da = None", moi.ten, m.ten);
                None
            }
        };
    }
    da_theo_lop(&mut moi.manh, &lop);
    (moi, hong)
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Trụ hở hai đầu bán kính `r`, cao `y0..y1`, tâm `x`; `kin` = thêm hai nắp.
    fn tru(x: f32, r: f32, y0: f32, y1: f32, kin: bool, d: &mut Vec<Vec3>, t: &mut Vec<[u32; 3]>) {
        const N: u32 = 24;
        let g = d.len() as u32;
        for y in [y0, y1] {
            d.extend((0..N).map(|i| { let (s, c) = (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos(); Vec3::new(x + r * c, y, r * s) }));
        }
        for i in 0..N {
            let j = (i + 1) % N;
            t.extend([[g + i, g + N + i, g + j], [g + j, g + N + i, g + N + j]]);
        }
        if kin {
            d.extend([Vec3::new(x, y0, 0.0), Vec3::new(x, y1, 0.0)]);
            t.extend((0..N).flat_map(|i| { let j = (i + 1) % N; [[g + 2 * N, g + i, g + j], [g + 2 * N + 1, g + N + j, g + N + i]] }));
        }
    }

    #[test]
    fn than_tran_bo_vai_om_giu_bo_phan_roi() {
        let (mut d, mut t) = (Vec::new(), Vec::new());
        tru(0.0, 0.15, 0.0, 1.0, true, &mut d, &mut t); // thân
        tru(0.6, 0.05, 0.4, 0.8, true, &mut d, &mut t); // bộ phận rời (tay) ở xa
        tru(0.0, 0.02, 0.5, 0.6, true, &mut d, &mut t); // bộ phận nằm trong (lưỡi)
        let giu = t.clone();
        assert!(than_tran(&d, &t) == giu, "không có vải ôm: giữ nguyên");
        tru(0.0, 0.152, 0.4, 0.6, false, &mut d, &mut t); // vải hở ôm cách da 2 mm
        assert!(than_tran(&d, &t) == giu, "vải ôm phải bị bỏ, phần khác giữ nguyên");
        assert!(than_tran(&[], &[]).is_empty());
    }

    #[test]
    fn do_rach_bo_qua_co_bat_canh_keo() {
        let mut m = Manh { ten: "ong".into(), ..Default::default() };
        tru(0.0, 0.15, 0.0, 1.0, true, &mut m.dinh, &mut m.tam);
        let goc = BoDo { manh: vec![m], ..Default::default() };
        let mut moi = goc.clone();
        moi.manh[0].dinh.iter_mut().for_each(|p| *p *= 1.3);
        assert!((do_rach(&goc, &moi)[0].1 - 1.0).abs() < 1e-3, "chỉ phóng to: không rách");
        moi.manh[0].dinh[0].x += 2.0;
        assert!(do_rach(&goc, &moi)[0].1 > RACH, "một đỉnh bị kéo ra 2 m: rách");
        moi.manh[0].dinh.push(Vec3::ZERO);
        assert!(do_rach(&goc, &moi).is_empty(), "đổi số đỉnh: không so được");
    }
}
