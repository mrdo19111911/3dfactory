//! Test GD-3.6: bố cục chung (thẻ, vùng 3D, Space, không đầu vào) + bảng báo lỗi (gộp, xoá).
mod chung;
use chung::*;
use egui::{Event, Key};
use xuong_bang::bao_loi::BangBaoLoi;
use xuong_bang::bo_cuc::{BangBoCuc, The};
use xuong_bang::chay_thu::phim;
use xuong_bang::kieu::*;
use xuong_bang::{cay_xuong, chon_do, chon_toc, chuyen_dong, dong_thoi_gian, gia, goc_nhin};
use xuong_bang::{nut_gat, tao_mat, tao_than, thong_tin, thu_vien};

/// Bố cục ở thẻ `the`, đã chạy 2 khung trống để egui dựng xong.
fn bo_cuc_o(p: &mut Phien, the: The, xem: &XemBoCuc) -> BangBoCuc {
    let mut b = BangBoCuc { the, ..Default::default() };
    p.khung(&mut b, xem, vec![]);
    p.khung(&mut b, xem, vec![]);
    b
}

fn mot_bang<B: Bang + Default>(gia: B::Xem)
where
    B::Xem: Default,
{
    for xem in [gia, B::Xem::default()] {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = TrongDai(B::default());
        assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0, "{} không vẽ", b.ten());
    }
}

#[test]
fn moi_bang_ve_khong_panic_rong_va_gia() {
    mot_bang::<thong_tin::BangThongTin>(gia::thong_tin());
    mot_bang::<goc_nhin::BangGocNhin>(gia::goc_nhin());
    mot_bang::<nut_gat::BangNutGat>(gia::nut_gat());
    mot_bang::<cay_xuong::BangCayXuong>(gia::cay_xuong());
    mot_bang::<tao_than::BangTaoThan>(gia::tao_than());
    mot_bang::<tao_mat::BangTaoMat>(gia::tao_mat());
    mot_bang::<chon_toc::BangChonToc>(gia::chon_toc());
    mot_bang::<chon_do::BangChonDo>(gia::chon_do());
    mot_bang::<chuyen_dong::BangChuyenDong>(gia::chuyen_dong());
    mot_bang::<dong_thoi_gian::BangDongThoiGian>(gia::dong_thoi_gian());
    mot_bang::<thu_vien::BangThuVien>(gia::thu_vien());
    mot_bang::<BangBaoLoi>(gia::bao_loi());
    for xem in [gia::bo_cuc(), gia::bo_cuc_rong()] {
        for the in The::TAT_CA {
            let mut p = Phien::moi(1280.0, 800.0);
            let mut b = bo_cuc_o(&mut p, the, &xem);
            assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
        }
    }
}

#[test]
fn vung_3d_con_it_nhat_nua_cua_so() {
    let toan = 1280.0 * 800.0;
    for (ten, xem) in [("giả", gia::bo_cuc()), ("rỗng", gia::bo_cuc_rong())] {
        for the in The::TAT_CA {
            let mut p = Phien::moi(1280.0, 800.0);
            let mut b = bo_cuc_o(&mut p, the, &xem);
            let kq = p.khung(&mut b, &xem, vec![]);
            let v = b.vung_3d;
            let ti_le = v.area() / toan;
            println!("[vung_3d] {ten}, thẻ {:?}: {:.0}×{:.0} tại {:?} = {:.1} %", the, v.width(), v.height(), v.min, ti_le * 100.0);
            assert_eq!(v, kq.con_trong, "vùng 3D trả về phải là phần còn trống");
            assert!(ti_le >= 0.5, "vùng 3D chỉ còn {:.1} %", ti_le * 100.0);
            assert!(v.left() >= 200.0 && v.bottom() < 800.0, "thiếu dải trái hoặc dải dưới: {v:?}");
        }
    }
    // Trường hợp xấu nhất: dải trái kéo tới tối đa 520 điểm (dải dưới giữ nguyên cao).
    let mut p = Phien::moi(1280.0, 800.0);
    let b = bo_cuc_o(&mut p, The::Tao, &gia::bo_cuc());
    let xau = (1280.0 - 520.0) * b.vung_3d.height() / toan;
    println!("[vung_3d] dải trái 520 điểm: {:.1} %", xau * 100.0);
    assert!(xau >= 0.5);
}

#[test]
fn doi_the_bang_bam_chuot() {
    let xem = gia::bo_cuc();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = bo_cuc_o(&mut p, The::Tao, &xem);
    for (k, the) in The::TAT_CA.into_iter().enumerate().rev() {
        let o = b.o_the[k];
        assert!(o.is_positive(), "thẻ {the:?} chưa có ô");
        let l = p.bam(&mut b, &xem, o.center());
        assert_eq!(b.the, the, "bấm thẻ {the:?}");
        assert!(l.is_empty(), "đổi thẻ không được phát lệnh: {l:?}");
    }
    // Sau khi đổi sang Xương, bảng cây xương thật sự được vẽ (có ô Hiện/Ẩn xương … tuỳ bảng): chỉ kiểm có hình.
    let o = b.o_the[2].center();
    p.bam(&mut b, &xem, o);
    assert_eq!(b.the, The::Xuong);
    assert!(p.khung(&mut b, &xem, vec![]).so_hinh > 0);
}

#[test]
fn space_phat_dung_mot_lenh_phat() {
    let xem = gia::bo_cuc();
    for the in The::TAT_CA {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = bo_cuc_o(&mut p, the, &xem);
        let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)], vec![]]);
        let phat: Vec<_> = l.iter().filter(|x| matches!(x, Lenh::Phat(_))).collect();
        assert_eq!(phat, [&Lenh::Phat(!xem.dong_thoi_gian.dang_phat)], "thẻ {the:?}: {l:?}");
        assert_eq!(l.len(), 1, "thẻ {the:?}: Space chỉ được phát 1 lệnh: {l:?}");
    }
}

#[test]
fn khong_dau_vao_khong_lenh() {
    for xem in [gia::bo_cuc(), gia::bo_cuc_rong()] {
        for the in The::TAT_CA {
            let mut p = Phien::moi(1280.0, 800.0);
            let mut b = BangBoCuc { the, ..Default::default() };
            let l = p.nhieu(&mut b, &xem, vec![vec![]; 10]);
            assert!(l.is_empty(), "thẻ {the:?}: {l:?}");
            // Chuột chỉ di qua (không bấm) cũng không phát lệnh.
            let l = p.nhieu(&mut b, &xem, vec![vec![Event::PointerMoved(egui::pos2(150.0, 300.0))], vec![]]);
            assert!(l.is_empty(), "thẻ {the:?} (di chuột): {l:?}");
        }
    }
}

fn dong(tang: Option<TangId>, s: &str, lan: u32) -> DongLoi {
    DongLoi { tang, noi_dung: s.into(), lan }
}

#[test]
fn bao_loi_gop_lap_va_xep_moi_truoc() {
    let loi = vec![
        dong(Some(TangId::Da), "panic", 1),
        dong(None, "không mở tệp", 1),
        dong(Some(TangId::Da), "panic", 2),
        dong(Some(TangId::Toc), "panic", 1), // cùng chữ, khác tầng → nhóm riêng
        dong(None, "không mở tệp", 0),       // lan 0 tính là 1
    ];
    let mut b = BangBaoLoi::default();
    b.gop(&loi);
    let ds: Vec<_> = b.nhom.iter().map(|n| (n.moi_nhat, n.lan)).collect();
    assert_eq!(ds, [(4, 2), (3, 1), (2, 3)]);
    // Vẽ được và không phát lệnh khi không bấm.
    let mut p = Phien::moi(1280.0, 800.0);
    let mut t = TrongDai(BangBaoLoi::default());
    let l = p.nhieu(&mut t, &XemBaoLoi { loi: loi.clone() }, vec![vec![]; 3]);
    assert!(l.is_empty());
    assert_eq!(t.0.nhom.len(), 3);
    // 10 000 dòng lặp 7 nội dung → 7 nhóm, tổng số lần đúng.
    let lon: Vec<_> = (0..10_000).map(|i| dong(None, ["a", "b", "c", "d", "e", "f", "g"][i % 7], 1)).collect();
    b.gop(&lon);
    assert_eq!(b.nhom.len(), 7);
    assert_eq!(b.nhom.iter().map(|n| n.lan).sum::<u32>(), 10_000);
}

#[test]
fn bao_loi_nut_xoa() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut t = TrongDai(BangBaoLoi::default());
    let xem = gia::bao_loi();
    p.khung(&mut t, &xem, vec![]);
    let o = t.0.o_xoa.center();
    let l = p.bam(&mut t, &xem, o);
    assert_eq!(l, [Lenh::Xem(LenhXem::XoaLoi)]);
    // Danh sách rỗng: nút tắt, bấm không phát gì.
    let rong = XemBaoLoi::default();
    p.khung(&mut t, &rong, vec![]);
    let o = t.0.o_xoa.center();
    let l = p.bam(&mut t, &rong, o);
    assert!(l.is_empty(), "{l:?}");
}
