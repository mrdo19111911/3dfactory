//! Kiểm độc lập (đợt 9): bảng Cài đặt & xuất (`BangCaiDat`) bằng đầu vào egui giả, không cửa sổ.
//! Khác test tác giả: bấm ở mép ô, bấm trượt ra ngoài, bấm liên tiếp khi `xem` chưa kịp đổi, bấm bằng bàn phím (Tab+Enter/Space),
//! hàng trăm khung im lặng, cửa sổ hẹp (các ô không tràn ngang, không chồng nhau, không NaN).
use egui::{Event, Key, Modifiers, Pos2, Rect};
use xuong_bang::cai_dat::{BangCaiDat, CHU_MO_PHONG};
use xuong_bang::chay_thu::{bam, chay_bang, chuot, ctx_moi, dau_vao, phim};
use xuong_bang::kieu::{CachGanDa, DangXuat, Lenh, LenhXem, XemCaiDat};

const TAT_CA: [&str; 6] = ["LBS", "DQS", "CoR", CHU_MO_PHONG, "Xuất GLB…", "Xuất VRM…"];

struct P {
    ctx: egui::Context,
    b: BangCaiDat,
    k: usize,
    rong: f32,
}

impl P {
    fn moi(rong: f32, xem: &XemCaiDat) -> Self {
        let mut p = P { ctx: ctx_moi(), b: BangCaiDat::default(), k: 0, rong };
        p.khung(xem, vec![]);
        p.khung(xem, vec![]);
        p
    }
    fn khung(&mut self, xem: &XemCaiDat, sk: Vec<Event>) -> Vec<Lenh> {
        self.k += 1;
        chay_bang(&self.ctx, &mut self.b, xem, dau_vao(self.rong, 800.0, sk, self.k as f64 / 60.0)).lenh
    }
    fn o(&self, chu: &str) -> Rect {
        self.b.vi_tri.lay(chu).unwrap_or_else(|| panic!("không thấy {chu}"))
    }
    fn bam_tai(&mut self, xem: &XemCaiDat, p: Pos2) -> Vec<Lenh> {
        let mut ra = Vec::new();
        for sk in bam(p).into_iter().chain([vec![]]) {
            ra.extend(self.khung(xem, sk));
        }
        ra
    }
}

#[test]
fn bam_giua_va_mep_o_dung_lenh_bam_ngoai_khong_phat() {
    let xem = XemCaiDat::default();
    let mut p = P::moi(1280.0, &xem);
    let mong = [
        ("DQS", vec![Lenh::DatCachGanDa(CachGanDa::Dqs)]),
        ("CoR", vec![Lenh::DatCachGanDa(CachGanDa::Cor)]),
        (CHU_MO_PHONG, vec![Lenh::BatMoPhongVai(true)]),
        ("Xuất GLB…", vec![Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))]),
        ("Xuất VRM…", vec![Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))]),
    ];
    for (chu, lenh) in mong {
        let o = p.o(chu);
        for diem in [o.center(), o.left_top() + egui::vec2(2.0, 2.0), o.right_bottom() - egui::vec2(2.0, 2.0)] {
            assert_eq!(p.bam_tai(&xem, diem), lenh, "{chu} tại {diem:?} (ô {o:?})");
        }
        // trượt ra ngoài 6 điểm phía trên/dưới ô: không phát gì
        for diem in [egui::pos2(o.center().x, o.top() - 6.0), egui::pos2(o.center().x, o.bottom() + 6.0)] {
            let l = p.bam_tai(&xem, diem);
            assert!(!l.contains(&lenh[0]), "{chu}: bấm ngoài ô ({diem:?}) mà vẫn phát {l:?}");
        }
    }
    // nhấn trong ô nhưng nhả ngoài ô: không phải bấm
    let o = p.o("Xuất VRM…");
    let mut ra = Vec::new();
    for sk in [vec![Event::PointerMoved(o.center())], vec![chuot(o.center(), true)], vec![Event::PointerMoved(o.center() + egui::vec2(0.0, 80.0))], vec![chuot(o.center() + egui::vec2(0.0, 80.0), false)], vec![]] {
        ra.extend(p.khung(&xem, sk));
    }
    assert!(ra.is_empty(), "nhấn trong, nhả ngoài vẫn phát {ra:?}");
}

#[test]
fn bam_lien_tiep_khi_xem_chua_doi_phat_moi_lan_khong_loi_gia_tri_dang_co() {
    // app chưa kịp đồng bộ xem: bấm DQS 3 lần → 3 lệnh y hệt (app phải coi lệnh trùng là không bước); bấm LBS (đang có) → 0
    let xem = XemCaiDat::default();
    let mut p = P::moi(1280.0, &xem);
    let c = p.o("DQS").center();
    let l: Vec<Lenh> = (0..3).flat_map(|_| p.bam_tai(&xem, c)).collect();
    assert_eq!(l, vec![Lenh::DatCachGanDa(CachGanDa::Dqs); 3]);
    let c = p.o("LBS").center();
    assert!((0..5).flat_map(|_| p.bam_tai(&xem, c)).count() == 0);
    // checkbox: bật/tắt theo xem chứ không tự đếm: xem=true → bấm = false
    let xem_bat = XemCaiDat { mo_phong_vai: true, ..Default::default() };
    let mut q = P::moi(1280.0, &xem_bat);
    let c = q.o(CHU_MO_PHONG).center();
    assert_eq!(q.bam_tai(&xem_bat, c), [Lenh::BatMoPhongVai(false)]);
    assert_eq!(q.bam_tai(&xem_bat, c), [Lenh::BatMoPhongVai(false)], "xem chưa đổi → vẫn false, không tự lật");
}

#[test]
fn ban_phim_tab_enter_space_kich_hoat_nut() {
    let xem = XemCaiDat::default();
    let mut p = P::moi(1280.0, &xem);
    let tab = |sh: bool| Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: if sh { Modifiers::SHIFT } else { Modifiers::NONE } };
    let mut ra = Vec::new();
    // Tab vài lần tới nút xuất rồi Enter; không đòi thứ tự cụ thể, chỉ: có lệnh thì phải hợp lệ, không sập, không lệnh lạ
    for _ in 0..8 {
        ra.extend(p.khung(&xem, vec![tab(false)]));
        ra.extend(p.khung(&xem, vec![]));
    }
    ra.extend(p.khung(&xem, vec![phim(Key::Enter, true)]));
    ra.extend(p.khung(&xem, vec![phim(Key::Enter, false)]));
    ra.extend(p.khung(&xem, vec![phim(Key::Space, true)]));
    ra.extend(p.khung(&xem, vec![phim(Key::Space, false)]));
    ra.extend(p.khung(&xem, vec![]));
    for l in &ra {
        assert!(matches!(l, Lenh::DatCachGanDa(_) | Lenh::BatMoPhongVai(_) | Lenh::Xem(LenhXem::Xuat(_))), "lệnh lạ từ bàn phím: {l:?}");
    }
    let _ = std::fs::create_dir_all(r"D:\single-person-v4\xuong\kiem\anh_moi\kiem_dot9");
    let _ = std::fs::write(r"D:\single-person-v4\xuong\kiem\anh_moi\kiem_dot9\gd_cai_dat_ban_phim.txt", format!("lệnh từ Tab/Enter/Space: {ra:?}"));
}

#[test]
fn nhieu_khung_im_lang_khong_phat_gi_va_o_on_dinh() {
    for xem in [XemCaiDat::default(), XemCaiDat { cach_gan: CachGanDa::Cor, mo_phong_vai: true }] {
        let mut p = P::moi(1280.0, &xem);
        let o0: Vec<Rect> = TAT_CA.iter().map(|c| p.o(c)).collect();
        for _ in 0..300 {
            assert!(p.khung(&xem, vec![]).is_empty());
        }
        let o1: Vec<Rect> = TAT_CA.iter().map(|c| p.o(c)).collect();
        assert_eq!(o0, o1, "ô nút nhảy khi không có đầu vào");
    }
}

#[test]
fn cua_so_hep_khong_tran_khong_chong_nhau() {
    let xem = XemCaiDat { cach_gan: CachGanDa::Dqs, mo_phong_vai: true };
    for rong in [120.0f32, 160.0, 220.0, 300.0, 480.0, 1280.0] {
        let p = P::moi(rong, &xem);
        let o: Vec<(&str, Rect)> = TAT_CA.iter().map(|c| (*c, p.o(c))).collect();
        for (c, r) in &o {
            assert!(r.is_finite() && r.is_positive(), "rộng {rong}: ô {c} hỏng {r:?}");
            assert!(r.min.x >= -0.5 && r.max.x <= rong + 0.5, "rộng {rong}: {c} tràn ngang {r:?}");
        }
        for i in 0..o.len() {
            for j in i + 1..o.len() {
                let (a, b) = (o[i].1.shrink(1.0), o[j].1.shrink(1.0));
                assert!(!a.intersects(b), "rộng {rong}: {} và {} chồng nhau ({:?} / {:?})", o[i].0, o[j].0, o[i].1, o[j].1);
            }
        }
    }
}

#[test]
fn bam_duoc_o_xa_goc_o_cua_so_hep() {
    // ở 220 điểm nút có thể xuống dòng: mỗi nút vẫn bấm được và đúng lệnh
    let xem = XemCaiDat::default();
    let mut p = P::moi(220.0, &xem);
    for (chu, mong) in [("Xuất GLB…", Lenh::Xem(LenhXem::Xuat(DangXuat::Glb))), ("Xuất VRM…", Lenh::Xem(LenhXem::Xuat(DangXuat::Vrm))), ("DQS", Lenh::DatCachGanDa(CachGanDa::Dqs))] {
        let c = p.o(chu).center();
        assert_eq!(p.bam_tai(&xem, c), [mong], "{chu} ở cửa sổ hẹp");
    }
}
