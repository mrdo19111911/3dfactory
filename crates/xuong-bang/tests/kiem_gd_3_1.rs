//! Kiểm độc lập GD-3.1 (thong_tin, goc_nhin, nut_gat, cay_xuong, cay_xuong_hang, xoay_tay, phong):
//! "Về 0" đúng 1 `XoayXuong`; bảng không phình rộng. Tự viết ca biên (NaN, không chọn, 5000 xương, tên dài…).
mod chung;
use chung::*;
use egui::{pos2, Event};
use std::collections::BTreeSet;
use xuong_bang::chay_thu::{chuot, ctx_moi, dau_vao, chay_bang};
use xuong_bang::kieu::*;
use xuong_bang::{cay_xuong::BangCayXuong, gia, goc_nhin::BangGocNhin, nut_gat::BangNutGat, thong_tin::BangThongTin};

fn xem_xoay(q: Quat, chon: Option<usize>) -> XemCayXuong {
    let mut x = cay_lon(8, &[], chon);
    x.xuong[3].xoay_tay = q;
    x
}

#[test]
fn ve_0_phat_dung_mot_xoay_xuong() {
    let qs = [
        Quat::from_rotation_y(0.3),
        Quat::from_xyzw(0.0, 0.0, 0.0, 0.5),                       // x=y=z=0 → coi là "chưa xoay": nút bị khoá
        Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0),                  // NaN vẫn phải về 0 được
        Quat::from_xyzw(0.5, 0.5, 0.5, 0.5),
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),        // khoá cân bằng Euler
        Quat::from_xyzw(1e30, -1e30, 0.0, 1.0),
    ];
    for (k, q) in qs.into_iter().enumerate() {
        for trong_dai in [false, true] {
            let mut p = Phien::moi(1280.0, 800.0);
            let xem = xem_xoay(q, Some(3));
            let (mut tran, mut dai) = (BangCayXuong::default(), TrongDai(BangCayXuong::default()));
            let (o, l) = if trong_dai {
                p.khung(&mut dai, &xem, vec![]);
                let o = dai.0.vi_tri.lay("Về 0");
                (o, o.map(|o| p.bam(&mut dai, &xem, o.center())))
            } else {
                p.khung(&mut tran, &xem, vec![]);
                let o = tran.vi_tri.lay("Về 0");
                (o, o.map(|o| p.bam(&mut tran, &xem, o.center())))
            };
            let da_xoay = !(q.x == 0.0 && q.y == 0.0 && q.z == 0.0);
            let o = o.unwrap_or_else(|| panic!("ca {k}: không có nút Về 0"));
            let l = l.unwrap();
            if da_xoay {
                assert_eq!(l.len(), 1, "ca {k} (trong dải {trong_dai}): phải đúng 1 lệnh, được {l:?}");
                match &l[0] {
                    Lenh::XoayXuong { xuong, cu: Some(c), moi: None } => {
                        assert_eq!(xuong, "xuong_003");
                        assert!(c.x.to_bits() == q.x.to_bits() && c.w.to_bits() == q.w.to_bits(), "cu không phải xoay hiện tại");
                    }
                    x => panic!("ca {k}: lệnh sai {x:?}"),
                }
            } else {
                assert!(l.is_empty(), "ca {k}: nút khoá mà vẫn phát {l:?} (nút {o:?})");
            }
            // sau đó, không bấm gì: 6 khung trống không phát gì thêm
            let them = if trong_dai { p.nhieu(&mut dai, &xem, vec![vec![]; 6]) } else { p.nhieu(&mut tran, &xem, vec![vec![]; 6]) };
            assert!(them.is_empty(), "ca {k}: tự phát lệnh khi không ai bấm: {them:?}");
        }
    }
}

#[test]
fn ve_0_bam_dang_do_nhan_giu_roi_tha_lech() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = BangCayXuong::default();
    let xem = xem_xoay(Quat::from_rotation_x(0.5), Some(3));
    p.khung(&mut b, &xem, vec![]);
    let o = b.vi_tri.lay("Về 0").unwrap().center();
    // chỉ nhấn, giữ 10 khung, chưa nhả → 0 lệnh
    let mut l = p.nhieu(&mut b, &xem, vec![vec![Event::PointerMoved(o)], vec![chuot(o, true)]]);
    l.extend(p.nhieu(&mut b, &xem, vec![vec![]; 10]));
    assert!(l.is_empty(), "mới nhấn đã phát: {l:?}");
    // nhả ngoài nút → không phát
    let l = p.nhieu(&mut b, &xem, vec![vec![Event::PointerMoved(pos2(o.x + 400.0, o.y + 300.0))], vec![chuot(pos2(o.x + 400.0, o.y + 300.0), false)], vec![]]);
    assert!(l.is_empty(), "nhả ngoài nút vẫn phát {l:?}");
    // bấm 2 lần cách nhau → 2 lệnh (bảng không tự nhớ "đã về 0": dữ liệu xem do app giữ)
    assert_eq!(p.bam(&mut b, &xem, o).len(), 1);
    assert_eq!(p.bam(&mut b, &xem, o).len(), 1);
}

#[test]
fn khong_chon_hoac_chon_sai_chi_so() {
    for chon in [None, Some(8), Some(usize::MAX)] {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangCayXuong::default();
        let xem = xem_xoay(Quat::from_rotation_y(0.4), chon);
        assert!(p.khung(&mut b, &xem, vec![]).lenh.is_empty());
        assert!(b.vi_tri.lay("Về 0").is_none(), "chon {chon:?}: không xương được chọn mà vẫn có nút Về 0");
        let o = b.vi_tri.lay("Về 0 tất cả").unwrap();
        let l = p.bam(&mut b, &xem, o.center());
        assert_eq!(l.len(), 3, "chon {chon:?}: về 0 tất cả (1 xương xoay) = BatDauKeo + 1 + KetThucKeo, được {l:?}");
    }
}

#[test]
fn ve_0_tat_ca_gop_mot_buoc() {
    for n in [0usize, 1, 2, 50, 200] {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangCayXuong::default();
        let xoay: Vec<usize> = (0..n).map(|i| i * 2 + 1).collect();
        let xem = cay_lon(n * 2 + 2, &xoay, None);
        p.khung(&mut b, &xem, vec![]);
        let o = b.vi_tri.lay("Về 0 tất cả").unwrap();
        let l = p.bam(&mut b, &xem, o.center());
        if n == 0 {
            assert!(l.is_empty(), "không xương nào xoay mà vẫn phát {l:?}");
            continue;
        }
        assert_eq!(l.first(), Some(&Lenh::BatDauKeo));
        assert_eq!(l.last(), Some(&Lenh::KetThucKeo));
        assert_eq!(l.iter().filter(|x| **x == Lenh::BatDauKeo).count(), 1, "n={n}: nhiều BatDauKeo");
        let ten: BTreeSet<_> = l[1..l.len() - 1].iter().map(|x| match x {
            Lenh::XoayXuong { xuong, moi: None, cu: Some(_) } => xuong.clone(),
            x => panic!("lệnh lạ trong nhóm {x:?}"),
        }).collect();
        assert_eq!(ten.len(), n, "n={n}: thiếu/trùng xương");
        assert_eq!(l.len(), n + 2);
    }
}

#[test]
fn keo_thanh_xoay_luon_huu_han_ke_ca_khi_bat_dau_la_nan() {
    let mut tong = 0usize;
    for q in [Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0), Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Quat::from_rotation_z(0.2), Quat::from_xyzw(0.0, 0.0, 0.0, 1e-30)] {
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangCayXuong::default();
        let xem = xem_xoay(q, Some(3));
        p.khung(&mut b, &xem, vec![]);
        let ve0 = b.vi_tri.lay("Về 0").map(|o| o.top()).unwrap_or(0.0);
        let s = p.ctx.style_of(egui::Theme::Dark);
        let cao = s.spacing.interact_size.y + s.spacing.item_spacing.y;
        for hang in 0..3 {
            let y = ve0 - cao * (3 - hang) as f32;
            let o = egui::Rect::from_min_max(pos2(b.vi_tri.lay("Về 0").unwrap().left(), y - 2.0), pos2(1260.0, y + cao - 4.0));
            let (tu, toi) = diem_keo(o);
            let l = p.keo(&mut b, &xem, tu, toi);
            tong += l.len();
            for x in &l {
                if let Lenh::XoayXuong { moi: Some(m), .. } = x {
                    assert!(m.is_finite() && (m.length() - 1.0).abs() < 1e-3, "q={q:?} hàng {hang}: quaternion phát ra không chuẩn: {m:?}");
                }
            }
            assert!(l.is_empty() || dung_mot_lan_keo(&l, |x| matches!(x, Lenh::XoayXuong { .. })), "q={q:?} hàng {hang}: dạng kéo sai {l:?}");
        }
    }
    assert!(tong > 20, "kéo thanh xoay gần như không phát lệnh ({tong}) — test vô nghĩa");
    println!("[GD-3.1] kéo 3 thanh xoay × 4 ca: {tong} lệnh, mọi quaternion hữu hạn & chuẩn");
}

fn rong_dai<B: Bang>(b: &mut B, xem: &B::Xem, so_khung: usize) -> Vec<f32> {
    let ctx = ctx_moi();
    let mut ben = TrongDai(PhanHoi);
    let _ = &mut ben;
    let mut w = Vec::new();
    let mut dai = TrongDaiRef { b, xem };
    for k in 0..so_khung {
        let r = chay_bang(&ctx, &mut dai, &(), dau_vao(1280.0, 800.0, vec![], k as f64 / 60.0));
        w.push(r.con_trong.left());
    }
    w
}
struct PhanHoi;
impl Bang for PhanHoi {
    type Xem = ();
    fn ten(&self) -> &'static str {
        "x"
    }
    fn ve(&mut self, _: &mut egui::Ui, _: &(), _: &mut Vec<Lenh>) {}
}
struct TrongDaiRef<'a, B: Bang> {
    b: &'a mut B,
    xem: &'a B::Xem,
}
impl<B: Bang> Bang for TrongDaiRef<'_, B> {
    type Xem = ();
    fn ten(&self) -> &'static str {
        "dai"
    }
    fn ve(&mut self, ui: &mut egui::Ui, _: &(), ra: &mut Vec<Lenh>) {
        egui::Panel::left("dai_kiem").default_size(300.0).size_range(220.0..=520.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("cuon_kiem").auto_shrink([false, false]).show(ui, |ui| self.b.ve(ui, self.xem, ra));
        });
    }
}

fn kiem_rong(ten: &str, w: &[f32], tran: f32) {
    let (lo, hi) = (w.iter().cloned().fold(f32::MAX, f32::min), w.iter().cloned().fold(0.0, f32::max));
    println!("[GD-3.1] {ten}: rộng dải {lo:.1}..{hi:.1} điểm qua {} khung", w.len());
    assert!(hi <= tran + 0.5, "{ten}: dải phình tới {hi} (> {tran})");
    assert!(hi - lo < 1.0, "{ten}: bề rộng dao động giữa các khung {lo}..{hi}");
}

#[test]
fn bang_khong_phinh_rong() {
    let dai = "Đ".repeat(400);
    let dai_ascii = "x".repeat(400);
    // dữ liệu thường: đúng 300
    kiem_rong("thong_tin", &rong_dai(&mut BangThongTin::default(), &gia::thong_tin(), 30), 300.0);
    kiem_rong("goc_nhin", &rong_dai(&mut BangGocNhin::default(), &gia::goc_nhin(), 30), 300.0);
    kiem_rong("nut_gat", &rong_dai(&mut BangNutGat::default(), &gia::nut_gat(), 30), 300.0);
    kiem_rong("cay_xuong", &rong_dai(&mut BangCayXuong::default(), &gia::cay_xuong(), 30), 300.0);
    // dữ liệu độc: tên rất dài (không khoảng trắng), 5000 xương, 5000 nút
    let tt = XemThongTin { tep: format!("D:/{dai_ascii}/{dai_ascii}.glb"), trang_thai: dai.clone(), so_dinh: usize::MAX, so_tam: usize::MAX, so_xuong: usize::MAX, ms_gan_da: f32::MAX, ..Default::default() };
    kiem_rong("thong_tin dài", &rong_dai(&mut BangThongTin::default(), &tt, 30), 520.0);
    let mut cx = cay_lon(5000, &[10, 4000], Some(4000));
    cx.xuong[7].ten = dai.clone();
    cx.xuong[8].ten = dai_ascii.clone();
    kiem_rong("cay_xuong 5000+tên dài", &rong_dai(&mut BangCayXuong::default(), &cx, 30), 520.0);
    let mut ng = nut_gat_lon(5000);
    ng.nut[3].ten = dai.clone();
    ng.nut[4].ten = dai_ascii;
    kiem_rong("nut_gat 5000+tên dài", &rong_dai(&mut BangNutGat::default(), &ng, 30), 520.0);
    // ô lọc có chữ rất dài
    let mut b = BangCayXuong::default();
    b.loc.dat(&dai);
    kiem_rong("cay_xuong lọc dài", &rong_dai(&mut b, &cay_lon(50, &[], None), 10), 520.0);
}

#[test]
fn du_lieu_rong_va_lon_khong_panic_va_nhanh() {
    let mut p = Phien::moi(1280.0, 800.0);
    let mut c = BangCayXuong::default();
    let mut n = BangNutGat::default();
    let (cx, ng) = (cay_lon(5000, &[1, 2, 3], Some(1)), nut_gat_lon(5000));
    let t = std::time::Instant::now();
    for _ in 0..10 {
        p.khung(&mut c, &cx, vec![]);
        p.khung(&mut n, &ng, vec![]);
    }
    let ms = t.elapsed().as_secs_f64() * 100.0;
    println!("[GD-3.1] 5000 xương + 5000 nút gạt: {ms:.2} ms/lượt (debug)");
    assert!(ms < 50.0, "dữ liệu lớn quá chậm: {ms} ms");
    // cha vòng tròn / cha trỏ ra ngoài / tự trỏ
    let mut hong = cay_lon(6, &[], Some(2));
    hong.xuong[1].cha = Some(2);
    hong.xuong[2].cha = Some(1);
    hong.xuong[3].cha = Some(99);
    hong.xuong[4].cha = Some(4);
    for _ in 0..3 {
        assert!(p.khung(&mut c, &hong, vec![]).lenh.is_empty());
    }
}
