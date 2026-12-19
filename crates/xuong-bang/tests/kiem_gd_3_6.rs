//! Kiểm độc lập GD-3.6 (bo_cuc.rs, bao_loi.rs): mọi bảng vẽ 1 khung không panic (rỗng / giả / XẤU / nhiều cỡ cửa sổ);
//! vùng 3D ≥ 50 % cửa sổ 1280×800 kể cả khi kéo dải trái rộng tối đa; Space chỉ phát đúng 1 Phat (cả sau khi bấm nút / gõ ô lọc).
//! Thêm: bảng báo lỗi với dữ liệu cực đoan, kéo thanh rồi đổi thẻ giữa chừng, fuzz sự kiện ngẫu nhiên.

#[path = "kiem_gd_3_6/tro_giup.rs"]
mod tro_giup;
#[path = "kiem_gd_3_6/bai.rs"]
mod bai;
use tro_giup::*;

mod chung;
use chung::*;
use egui::{pos2, Event, Key, Modifiers, Pos2};
use std::time::Instant;
use xuong_bang::bo_cuc::{BangBoCuc, The, KHOANG_TRAI};
use xuong_bang::chay_thu::{chuot, phim};
use xuong_bang::kieu::*;
use xuong_bang::{gia, tao_than::BangTaoThan};

#[test]
fn moi_bang_mot_khung_ba_loai_du_lieu_nhieu_co() {
    use xuong_bang::*;
    let mut so = 0;
    for (rong, cao) in [(1.0f32, 1.0f32), (64.0, 64.0), (320.0, 240.0), (1280.0, 800.0), (3840.0, 2160.0)] {
        for (loai, x) in ba_bo() {
            mot_bang::<thong_tin::BangThongTin>("thong_tin", &x.thong_tin, rong, cao);
            mot_bang::<goc_nhin::BangGocNhin>("goc_nhin", &x.goc_nhin, rong, cao);
            mot_bang::<nut_gat::BangNutGat>("nut_gat", &x.nut_gat, rong, cao);
            mot_bang::<cay_xuong::BangCayXuong>("cay_xuong", &x.cay_xuong, rong, cao);
            mot_bang::<tao_than::BangTaoThan>("tao_than", &x.tao_than, rong, cao);
            mot_bang::<tao_mat::BangTaoMat>("tao_mat", &x.tao_mat, rong, cao);
            mot_bang::<chon_toc::BangChonToc>("chon_toc", &x.chon_toc, rong, cao);
            mot_bang::<chon_do::BangChonDo>("chon_do", &x.chon_do, rong, cao);
            mot_bang::<chuyen_dong::BangChuyenDong>("chuyen_dong", &x.chuyen_dong, rong, cao);
            mot_bang::<dong_thoi_gian::BangDongThoiGian>("dong_thoi_gian", &x.dong_thoi_gian, rong, cao);
            mot_bang::<thu_vien::BangThuVien>("thu_vien", &x.thu_vien, rong, cao);
            mot_bang::<bao_loi::BangBaoLoi>("bao_loi", &x.bao_loi, rong, cao);
            for the in The::TAT_CA {
                let mut p = Phien::moi(rong, cao);
                let mut b = BangBoCuc { the, ..Default::default() };
                for _ in 0..3 {
                    assert!(p.khung(&mut b, &x, vec![]).so_hinh > 0, "bố cục {loai} {the:?} {rong}×{cao}");
                }
            }
            so += 1;
        }
    }
    println!("[GD-3.6] 12 bảng + bố cục (3 thẻ) × 3 loại dữ liệu × 5 cỡ cửa sổ ({so} lượt): 0 panic");
}

#[test]
fn vung_3d_nua_cua_so_ca_khi_keo_dai_toi_da() {
    let mut thap_nhat = f32::MAX;
    for (loai, xem) in ba_bo() {
        for the in The::TAT_CA {
            let (ty0, trai0) = do_3d(the, &xem, 1280.0, 800.0, None);
            let (ty1, trai1) = do_3d(the, &xem, 1280.0, 800.0, Some(1270.0));
            let (ty2, trai2) = do_3d(the, &xem, 1280.0, 800.0, Some(2.0));
            println!("[GD-3.6] {loai} {the:?}: mặc định trái={trai0:.0} 3D={:.1} % | kéo tối đa trái={trai1:.0} 3D={:.1} % | kéo tối thiểu trái={trai2:.0} 3D={:.1} %", ty0 * 100.0, ty1 * 100.0, ty2 * 100.0);
            assert!(trai0 >= 500.0 || trai1 > trai0 + 100.0, "{loai} {the:?}: kéo cạnh dải không đổi bề rộng ({trai0} → {trai1}): phép thử không có hiệu lực");
            assert!(trai1 <= KHOANG_TRAI.end() + 20.0, "dải trái vượt khoảng cho phép: {trai1}");
            assert!(ty0 >= 0.5 && ty1 >= 0.5 && ty2 >= 0.5, "{loai} {the:?}: vùng 3D < 50 %: {ty0} {ty1} {ty2}");
            thap_nhat = thap_nhat.min(ty1);
        }
    }
    println!("[GD-3.6] vùng 3D thấp nhất khi kéo dải tối đa: {:.2} % cửa sổ 1280×800", thap_nhat * 100.0);
}

#[test]
fn vung_3d_khi_cua_so_khac() {
    // chỉ ghi số (không có tiêu chí): 1920×1080, 1024×768, 1366×768
    for (r, c) in [(1920.0f32, 1080.0f32), (1024.0, 768.0), (1366.0, 768.0), (1280.0, 720.0)] {
        let (ty, _) = do_3d(The::Tao, &gia::bo_cuc(), r, c, Some(r - 10.0));
        println!("[GD-3.6] cửa sổ {r}×{c}, dải kéo tối đa: vùng 3D {:.1} %", ty * 100.0);
    }
}

#[test]
fn space_dung_mot_lenh_theo_hoan_canh() {
    let xem = gia::bo_cuc();
    for the in The::TAT_CA {
        // 1. bấm Space thẳng
        let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc { the, ..Default::default() });
        p.khung(&mut b, &xem, vec![]);
        p.khung(&mut b, &xem, vec![]);
        let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)], vec![]]);
        assert_eq!(l, vec![Lenh::Phat(!xem.dong_thoi_gian.dang_phat)], "{the:?} thẳng");
        // 2. sau khi bấm một thẻ (nút của chính bố cục) rồi Space
        let o = b.o_the[2].center();
        let l0 = p.bam(&mut b, &xem, o);
        let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)], vec![]]);
        println!("[GD-3.6] {the:?}: sau khi bấm thẻ 'Xương' ({} lệnh) rồi Space → {} lệnh Phat", l0.len(), so_phat(&l));
        assert!(l0.is_empty());
        assert_eq!(so_phat(&l), 1, "{the:?}: Space sau khi bấm thẻ phải vẫn phát 1 Phat: {l:?}");
    }
    // 3. bấm nút "Phát" của dòng thời gian bằng chuột rồi Space: 1 lệnh cho chuột, 1 lệnh cho Space
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc::default());
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    let o = b.dong_thoi_gian.vi_tri.lay("Phát").unwrap().center();
    let l = p.bam(&mut b, &xem, o);
    assert_eq!(l, vec![Lenh::Phat(!xem.dong_thoi_gian.dang_phat)]);
    let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)], vec![]]);
    println!("[GD-3.6] sau khi bấm nút Phát bằng chuột rồi Space → {l:?}");
    assert_eq!(l, vec![Lenh::Phat(!xem.dong_thoi_gian.dang_phat)], "Space sau khi bấm nút Phát: phải đúng 1 Phat");
}

#[test]
fn space_khi_go_vao_o_loc_khong_phat() {
    let xem = gia::bo_cuc();
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc::default());
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    let o = b.tao_than.loc.o;
    p.bam(&mut b, &xem, o.center());
    p.khung(&mut b, &xem, vec![]);
    let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true), Event::Text(" ".into())], vec![phim(Key::Space, false)], vec![]]);
    assert_eq!(so_phat(&l), 0, "gõ dấu cách vào ô lọc không được phát/dừng: {l:?}");
    assert_eq!(b.tao_than.loc.chu(), " ", "ô lọc phải nhận dấu cách");
    // dải dưới không có clip: Space không phát gì
    let mut xem = gia::bo_cuc();
    xem.dong_thoi_gian.dai = 0.0;
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc::default());
    p.khung(&mut b, &xem, vec![]);
    let l = p.nhieu(&mut b, &xem, vec![vec![phim(Key::Space, true)], vec![phim(Key::Space, false)]]);
    assert_eq!(so_phat(&l), 0, "không có clip: {l:?}");
}

#[test]
fn bao_loi_cuc_doan() {
    bai::bao_loi_cuc_doan()
}

#[test]
fn keo_thanh_roi_doi_the_giua_chung() {
    // Bấm chuột trên thanh rồi (bằng mã) đổi thẻ khi chuột còn giữ: lệnh phải cân (BatDauKeo/KetThucKeo).
    let mut xem = gia::bo_cuc();
    let (mut p, mut b) = (Phien::moi(1280.0, 4000.0), BangBoCuc::default());
    p.khung(&mut b, &xem, vec![]);
    p.khung(&mut b, &xem, vec![]);
    let (tu, toi) = diem_keo(b.tao_than.ds.o_hang(0).unwrap());
    let mut tat = vec![];
    let chay = |p: &mut Phien, b: &mut BangBoCuc, xem: &mut XemBoCuc, sk: Vec<Event>| {
        let kq = p.khung(b, xem, sk);
        for x in &kq.lenh {
            if let Lenh::DatThanh { ten, moi, tang: TangId::Than, .. } = x {
                if let Some(t) = xem.tao_than.thanh.iter_mut().find(|t| &t.ten == ten) { t.gia_tri = moi.unwrap_or(t.mac_dinh); }
            }
        }
        kq.lenh
    };
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![Event::PointerMoved(tu)]));
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![chuot(tu, true)]));
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![Event::PointerMoved(pos2((tu.x + toi.x) / 2.0, tu.y))]));
    assert!(tat.contains(&Lenh::BatDauKeo), "{tat:?}");
    b.the = The::Xuong; // đổi thẻ khi đang kéo (vd. bàn phím/lệnh ngoài)
    for _ in 0..3 {
        tat.extend(chay(&mut p, &mut b, &mut xem, vec![Event::PointerMoved(toi)]));
    }
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![chuot(toi, false)]));
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![]));
    let bat = tat.iter().filter(|l| **l == Lenh::BatDauKeo).count();
    let ket = tat.iter().filter(|l| **l == Lenh::KetThucKeo).count();
    println!("[GD-3.6] kéo thanh rồi đổi thẻ giữa chừng: {bat} BatDauKeo, {ket} KetThucKeo trong lúc ở thẻ Xương");
    b.the = The::Tao;
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![]));
    tat.extend(chay(&mut p, &mut b, &mut xem, vec![]));
    let ket2 = tat.iter().filter(|l| **l == Lenh::KetThucKeo).count();
    println!("[GD-3.6] sau khi quay lại thẻ Tạo: {ket2} KetThucKeo");
    assert_eq!(bat, ket2, "kéo dở dang khi đổi thẻ: BatDauKeo {bat} ≠ KetThucKeo {ket2} ngay cả sau khi quay lại");
    // Ghi nhận (không phải tiêu chí GD-3.6): trong lúc ở thẻ khác, nhóm hoàn tác vẫn mở.
    println!("[GD-3.6] ghi nhận: KetThucKeo trong lúc ở thẻ khác = {ket} (BatDauKeo {bat})");
}

#[test]
fn fuzz_su_kien_ngau_nhien_khong_panic() {
    let phim_ds = [Key::Space, Key::Enter, Key::Tab, Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Escape, Key::Backspace, Key::Delete, Key::Home, Key::End, Key::A, Key::PageDown];
    let chu = ["a", " ", "é", "😀", "\n", "jaw", "\t", "Đầu"];
    let mut ng = Ngau(2025);
    let mut tong = 0usize;
    for (loai, xem) in ba_bo() {
        for the in The::TAT_CA {
            let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc { the, ..Default::default() });
            let mut dang_keo = 0i32;
            for k in 0..700 {
                let mut sk = vec![];
                for _ in 0..(ng.f() * 3.0) as usize {
                    let pos: Pos2 = pos2(ng.f() * 1300.0 - 10.0, ng.f() * 820.0 - 10.0);
                    sk.push(match (ng.f() * 9.0) as u32 {
                        0 | 1 | 2 => Event::PointerMoved(pos),
                        3 => chuot(pos, true),
                        4 => chuot(pos, false),
                        5 => Event::Key { key: *ng.chon(&phim_ds), physical_key: None, pressed: ng.f() < 0.6, repeat: ng.f() < 0.2, modifiers: if ng.f() < 0.2 { Modifiers::CTRL } else { Modifiers::NONE } },
                        6 => Event::Text((*ng.chon(&chu)).into()),
                        7 => Event::Zoom(0.5 + ng.f() * 2.0),
                        _ => Event::PointerGone,
                    });
                }
                if k % 97 == 0 {
                    b.the = *ng.chon(&The::TAT_CA);
                }
                let kq = p.khung(&mut b, &xem, sk);
                tong += 1;
                for l in &kq.lenh {
                    match l {
                        Lenh::BatDauKeo => dang_keo += 1,
                        Lenh::KetThucKeo => dang_keo -= 1,
                        Lenh::DatThanh { moi: Some(v), .. } | Lenh::DatNutGat { moi: Some(v), .. } => {
                            if loai != "xấu" { assert!(v.is_finite(), "{loai}: DatThanh không hữu hạn {v}"); }
                        }
                        _ => {}
                    }
                }
                assert!(dang_keo >= -1, "{loai} {the:?}: KetThucKeo dư ở khung {k}");
            }
        }
    }
    println!("[GD-3.6] fuzz: {tong} khung sự kiện ngẫu nhiên (3 loại dữ liệu × 3 thẻ), 0 panic");
}

#[test]
fn khung_bo_cuc_lon_van_nhanh() {
    // 60 thanh thân + 52 núm + 8 tóc + 12 đồ: đo 1 khung bố cục đầy đủ (chỉ ghi số, debug)
    let xem = gia::bo_cuc();
    let (mut p, mut b) = (Phien::moi(1280.0, 800.0), BangBoCuc::default());
    for _ in 0..5 {
        p.khung(&mut b, &xem, vec![]);
    }
    let mut ms = vec![];
    for _ in 0..200 {
        let t = Instant::now();
        p.khung(&mut b, &xem, vec![]);
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    ms.sort_by(f64::total_cmp);
    println!("[GD-3.6] bố cục thẻ Tạo (dữ liệu giả): p50 {:.2} ms, p99 {:.2} ms (debug)", ms[100], ms[198]);
    let _ = BangTaoThan::default();
}
