//! DA-5.1: cổng da trên 3 dáng người — mặc định (Antonia) và 2 cực trị thanh trượt do NGUON cấp (`xuong/vang/da/KHOA_DANG.md`). Mỗi dáng: dáng
//! cộng xương phụ mặc định (DA-5.2: cấu hình #14, 206 xương; nền N v5), LBS, cắt k = `NEN_K` (như `tests/nen_cong.rs`), 17 tư thế × 10 chỉ số; không panic, không
//! NaN (trừ lồi/lõm ở ô mà nền Python cũng NaN), số hữu hạn, trong khoảng hợp lý; in bảng Markdown (chép vào
//! `NEN.md` mục "Ba dáng người (DA-5.1)"). Ngưỡng mm của cổng đã nhân tỉ lệ cỡ người s.
//! Đợt 13: xương phụ mặc định = `them_mac_dinh` (#14 + #18 + #16), `nam_tay` mới, nền N v6 (`chung_cong::ch_cong`).
//! Chạy: `cargo test -p xuong-do-da --release --test ba_dang -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "ba_dang/bang.rs"]
mod bang;
#[path = "ba_dang/dang.rs"]
mod dang;

use bang::{dung_bang, gia_tri, loi_chung, loi_o, md, truot_them, BangDang, COT};
use chung_cong::{ch_cong, lbs, nap_nen, vrm_cua_ten};
use dang::{nap, Dang, CUC_TRI_1, CUC_TRI_2, LY_DO_THIEU, MAC_DINH};
use xuong_do_da::cong::chay_cong_k;
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::TEN_17;

/// Chạy cổng N (bật xương phụ, k mặc định) trên dáng `d`, kiểm số, trả bảng. Thiếu file dáng → panic `LY_DO_THIEU`.
fn chay_dang(d: &Dang) -> BangDang {
    let nv = nap(d).unwrap_or_else(|| panic!("{}: {LY_DO_THIEU}", d.ma));
    let phu = xuong_phu::chuoi::mac_dinh();
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("thêm xương phụ");
    let kq = chay_cong_k(&nvp, &lbs, &phu, CapCong::N, &ch_cong());
    let (nen, _, _) = nap_nen("nen_antonia_phu18_k6_v6");
    let nan_ok = |tt: &str, vr: &str| {
        nen.iter().find(|g| g.tu_the == tt && g.vung == vr).map_or((false, false), |g| (g.loi.is_nan(), g.lom.is_nan()))
    };
    let mut loi: Vec<String> = kq.o.iter().flat_map(|o| loi_o(o, nvp.tam.len(), nan_ok(&o.tu_the, &vrm_cua_ten(&nvp.khung, &o.vung)))).collect();
    loi.extend(loi_chung(&kq));
    let b = dung_bang(d.mo_ta, &nvp, &kq);
    println!("\n{}", md(&b));
    assert!(loi.is_empty(), "{}: số hỏng / ngoài khoảng:\n{loi:#?}", d.ma);
    assert_eq!((kq.o.len(), b.hang.len()), (67, 17), "{}: thiếu ô", d.ma);
    b
}

/// Khung bảng: đủ 3 dáng khác nhau, 10 cột; cả 3 dáng nạp được, cùng topology với Antonia.
#[test]
fn khai_bao_ba_dang() {
    let ds = [MAC_DINH, CUC_TRI_1, CUC_TRI_2];
    assert_eq!(ds.map(|d| d.golden).iter().collect::<std::collections::BTreeSet<_>>().len(), 3);
    assert_eq!((COT.len(), TEN_17.len()), (10, 17));
    let nv = nap(&MAC_DINH).expect("Antonia");
    assert!(!nv.dinh.is_empty() && nv.da.is_some());
    for d in [CUC_TRI_1, CUC_TRI_2] {
        let c = nap(&d).unwrap_or_else(|| panic!("{}: {LY_DO_THIEU}", d.ma));
        assert_eq!((c.dinh.len(), &c.tam, c.khung.xuong.len()), (nv.dinh.len(), &nv.tam, nv.khung.xuong.len()), "{}", d.ma);
        assert!(c.dinh.iter().all(|p| p.is_finite()), "{}: đỉnh không hữu hạn", d.ma);
    }
}

/// Gom ô: giá trị tệ nhất theo từng cột, NaN đếm riêng, trượt N của một vùng làm trượt cả ô.
#[test]
fn gom_o_te_nhat_va_nan() {
    let nv = nap(&MAC_DINH).expect("Antonia");
    let ten = nv.khung.xuong[nv.khung.vrm_xuong(xuong_kieu::kieu::TenVrm::LeftLowerArm).unwrap()].ten.clone();
    let cs = |v: f32, lat: u32, loi: f32| ChiSo { v_v0: v, r_r0: 1.0, lat, canh_max: 1.0, canh_min: 1.0, loi_mm: loi, ..Default::default() };
    let o = |c: ChiSo, truot: Vec<String>| KetQuaTuThe { tu_the: "khuyu_90".into(), vung: ten.clone(), chi_so: c, nguong: Nguong::default(), truot };
    let kq = KetQuaCong { o: vec![o(cs(1.02, 3, f32::NAN), vec![]), o(cs(0.95, 1, 2.0), vec!["v_min".into()])], ..Default::default() };
    let b = dung_bang("thu", &nv, &kq);
    let h = &b.hang[TEN_17.iter().position(|t| *t == "khuyu_90").unwrap()];
    assert_eq!((h[0].gia_tri as f32, h[2].gia_tri, h[8].gia_tri, h[8].nan), (0.95, 3.0, 2.0, 1));
    assert!(!h[0].dat_n && h[2].dat_n);
    assert_eq!(gia_tri(&kq.o[0].chi_so)[2], 3.0);
    assert!(!loi_o(&kq.o[0], 10, (false, false)).is_empty() && loi_o(&kq.o[0], 10, (true, false)).is_empty());
}

/// Dáng mặc định: cổng N ĐẠT như `nen_cong` (bảng làm mốc so cho 2 dáng cực trị).
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_dang_mac_dinh() {
    let b = chay_dang(&MAC_DINH);
    assert!(b.dem().0 == 170 && b.chung_n.is_empty(), "dáng mặc định phải đạt N 170/170: {:?}", b.dem());
}

fn cong_cuc_tri(d: &Dang) {
    let b = chay_dang(d);
    let goc = chay_dang(&MAC_DINH);
    let t = truot_them(&goc, &b);
    println!("{} — ô đạt ở mặc định nhưng trượt ở dáng này ({}):\n{}", d.ma, t.len(), t.join("\n"));
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_dang_cuc_tri_1() {
    cong_cuc_tri(&CUC_TRI_1);
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_dang_cuc_tri_2() {
    cong_cuc_tri(&CUC_TRI_2);
}
