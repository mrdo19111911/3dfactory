//! KIỂM ĐỘC LẬP DONG-0.3 (file của người kiểm): mọi BVH giả của `xuong_dong_nhap::gia` qua `doc_bvh`.
//! Hợp lệ → Ok và khớp số đếm độc lập (khớp, End Site, kênh, khung, Frame Time, dữ liệu); hỏng → Err `BvhHong`
//! đúng số dòng ghi trong gia VÀ đúng số dòng người kiểm tự xác định (quy ước "dòng của từ sai đầu tiên";
//! BVH là định dạng theo dòng: CHANNELS và mỗi khung MOTION kết thúc ở cuối dòng của nó).

use xuong_dong_nhap::bvh_doc::doc_bvh;
use xuong_dong_nhap::gia::*;
use xuong_dong_nhap::kieu::*;

/// (số khớp, số End Site, tổng kênh, số khung, Frame Time, dữ liệu phẳng) đếm thô, không dùng bvh_doc.
fn dem(s: &str) -> (usize, usize, usize, usize, f64, Vec<f64>) {
    let tu: Vec<&str> = s.split_whitespace().collect();
    let khop = tu.iter().filter(|w| **w == "ROOT" || **w == "JOINT").count();
    let cuoi = tu.windows(2).filter(|w| w[0] == "End" && w[1] == "Site").count();
    let kenh: usize = tu.windows(2).filter(|w| w[0] == "CHANNELS").map(|w| w[1].parse::<usize>().unwrap()).sum();
    let vi_tri = |k: &str| tu.iter().position(|w| *w == k).unwrap();
    let so_khung: usize = tu[vi_tri("Frames:") + 1].parse().unwrap();
    let giay: f64 = tu[vi_tri("Time:") + 1].parse().unwrap();
    let du_lieu: Vec<f64> = tu[vi_tri("Time:") + 2..].iter().map(|w| w.parse().unwrap()).collect();
    (khop, cuoi, kenh, so_khung, giay, du_lieu)
}

#[test]
fn moi_bvh_hop_le_doc_ok_va_khop_dem() {
    let ds = bvh_hop_le();
    assert!(ds.len() >= 6, "cần ≥ 6 BVH hợp lệ, có {}", ds.len());
    let mut co = [false; 6]; // 3 kênh, 6 kênh, ZXY, YXZ, CRLF, tab
    for (ten, s) in &ds {
        let b = doc_bvh(s).unwrap_or_else(|e| panic!("{ten}: {e}"));
        let (khop, cuoi, kenh, so_khung, giay, du_lieu) = dem(s);
        assert_eq!(b.nut.len(), khop, "{ten}: số khớp");
        assert_eq!(b.nut.iter().filter(|n| n.cuoi.is_some()).count(), cuoi, "{ten}: End Site");
        assert_eq!(b.nut.iter().map(|n| n.kenh.len()).sum::<usize>(), kenh, "{ten}: tổng kênh");
        assert_eq!((b.so_khung, b.giay_moi_khung), (so_khung, giay), "{ten}");
        assert_eq!(b.du_lieu, du_lieu, "{ten}: dữ liệu");
        assert_eq!(du_lieu.len(), so_khung * kenh, "{ten}: dữ liệu = khung × kênh");
        assert!(b.nut[0].cha.is_none() && b.nut.iter().skip(1).all(|n| n.cha.is_some_and(|c| c < b.nut.len())));
        co[0] |= b.nut.iter().any(|n| n.kenh.len() == 3);
        co[1] |= b.nut.iter().any(|n| n.kenh.len() == 6);
        co[2] |= s.contains("Zrotation Xrotation Yrotation");
        co[3] |= s.contains("Yrotation Xrotation Zrotation");
        co[4] |= s.contains("\r\n");
        co[5] |= s.contains('\t');
    }
    assert_eq!(co, [true; 6], "đủ loại: 3/6 kênh, ZXY, YXZ, CRLF, tab");
    // CRLF và tab phải cho cùng kết quả với bản LF/khoảng trắng.
    assert_eq!(doc_bvh(&bvh_crlf()).unwrap(), doc_bvh(BVH_NHO).unwrap());
    assert_eq!(doc_bvh(BVH_TAB).unwrap(), doc_bvh(BVH_NHO).unwrap());
}

/// Dòng lỗi người kiểm tự xác định cho từng file hỏng của gia (lý do kèm theo).
const DONG_TU_XAC_DINH: [(&str, usize); 5] = [
    ("thieu_ngoac", 6),    // sau CHANNELS dòng 5 cần JOINT/End/`}`, gặp MOTION ở dòng 6
    ("so_hong", 20),       // 'abc' ở dòng 20
    ("thieu_gia_tri", 19), // khung 1 (dòng 19) có 8 số, cần 9 — khung kết thúc ở cuối dòng
    ("thieu_ten_kenh", 9), // CHANNELS 3 ở dòng 9 chỉ có 2 tên — kênh kết thúc ở cuối dòng (nếu đếm từ liên tục thì 'End' dòng 10)
    ("kenh_la", 9),        // 'Wrotation' ở dòng 9
];

#[test]
fn moi_bvh_hong_err_dung_dong() {
    assert!(BVH_HONG_DS.len() >= 3);
    for (ten, s, dong_gia) in BVH_HONG_DS {
        let mong = DONG_TU_XAC_DINH.iter().find(|(t, _)| *t == ten).map(|(_, d)| *d).expect(ten);
        assert_eq!(dong_gia, mong, "{ten}: gia ghi dòng {dong_gia}, người kiểm xác định {mong}");
        match doc_bvh(s) {
            Err(LoiDong::BvhHong { dong, ly_do }) => assert_eq!(dong, dong_gia, "{ten}: bvh_doc báo dòng {dong} ({ly_do})"),
            khac => panic!("{ten}: cần Err BvhHong, được {khac:?}"),
        }
        // CRLF không được đổi số dòng.
        match doc_bvh(&s.replace('\n', "\r\n")) {
            Err(LoiDong::BvhHong { dong, .. }) => assert_eq!(dong, dong_gia, "{ten} (CRLF)"),
            khac => panic!("{ten} (CRLF): {khac:?}"),
        }
    }
}
