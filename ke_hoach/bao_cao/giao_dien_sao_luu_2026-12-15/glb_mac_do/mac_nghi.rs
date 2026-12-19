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
use crate::kieu::{BoDo, LoaiManh, ThanMac, TruongKc};
use crate::nap_bit::bo_nap;
use crate::phan_loai_manh::phan_loai_bo;
use crate::theo_dang::do_doi;
use crate::thu_tu_lop::{da_theo_lop, suy_thu_tu, xep_lop, ThuTuLop};
use crate::vua_dang::{ti_le_cao, vua_dang_do, ThamSoVua};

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
