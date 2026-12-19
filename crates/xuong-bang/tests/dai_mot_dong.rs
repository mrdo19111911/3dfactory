//! Dải Góc nhìn đúng MỘT dòng ở cả 4 trạng thái (tắt hết / Lệch pháp tuyến / đã Tách / cả hai), với chữ cỡ 16 như app thật,
//! cửa sổ 1280×800, dải trái 520, dữ liệu đầy đủ (gói đèn có tham số). Ánh sáng nằm trên thanh trên cùng; chú giải nằm dưới dải.
mod chung;
use chung::Phien;
use egui::{Rect, TextStyle};
use xuong_bang::bo_cuc::BangBoCuc;
use xuong_bang::chay_thu::ctx_moi;
use xuong_bang::gia;
use xuong_bang::kieu::*;
use xuong_bang::kieu_xem::TachXem;

static MAU: [[u8; 3]; 20] = [[60, 120, 220]; 20];

/// Phiên có chữ cỡ 16 giống `ung_dung_trang_thai::dat_co_chu`.
fn phien() -> Phien {
    let ctx = ctx_moi();
    ctx.global_style_mut(|s| {
        for (k, c) in [(TextStyle::Body, 16.0), (TextStyle::Button, 16.0), (TextStyle::Heading, 20.0), (TextStyle::Small, 13.0), (TextStyle::Monospace, 15.0)] {
            if let Some(f) = s.text_styles.get_mut(&k) {
                f.size = c;
            }
        }
    });
    Phien { ctx, k: 0, rong: 1280.0, cao: 800.0 }
}

fn xem(lpt: bool, cn: bool) -> XemBoCuc {
    let mut x = gia::bo_cuc();
    x.goc_nhin = XemGocNhin {
        lech_phap_tuyen: lpt.then_some(&MAU[..]),
        tach: if cn { TachXem { ap: Some(NguongTach::default()), so_vuot: None, so_tam: (70_000, 1_234_567), cham_tran: false } } else { TachXem::default() },
        tham_so: gia::tham_so(),
        ..gia::goc_nhin()
    };
    x
}

fn chay(lpt: bool, cn: bool) -> (Phien, BangBoCuc, XemBoCuc) {
    let mut p = phien();
    let x = xem(lpt, cn);
    let mut b = BangBoCuc::default();
    for _ in 0..4 {
        p.khung(&mut b, &x, vec![]);
    }
    (p, b, x)
}

const TRONG_DAI: [&str; 8] = ["Trước", "Bên", "Sau", "Vừa khung", "Khung dây", "Hiện xương", "Lệch pháp tuyến", "Tách tam giác"];

#[test]
fn dai_mot_dong_ca_bon_trang_thai() {
    let mut cao_dai = vec![];
    for (lpt, cn) in [(false, false), (true, false), (false, true), (true, true)] {
        let (_p, b, _) = chay(lpt, cn);
        let ten: Vec<&str> = TRONG_DAI.to_vec();
        let ys: Vec<(&str, Rect)> = ten.iter().map(|t| (*t, b.goc_nhin.vi_tri.lay(t).unwrap_or_else(|| panic!("thiếu {t}")))).collect();
        let y0 = ys[0].1.center().y;
        for (t, o) in &ys {
            println!("[dai {lpt} {cn}] {t}: x {:.0}..{:.0} (rộng {:.0}) y {:.1}", o.left(), o.right(), o.width(), o.center().y);
            assert!((o.center().y - y0).abs() <= 2.0, "lpt={lpt} cn={cn}: {t} lệch dòng ({:.1} so với {y0:.1})", o.center().y);
            assert!(o.right() <= 1280.0, "{t} tràn cửa sổ");
        }
        cao_dai.push(b.vung_3d.top());
    }
    println!("[dai] đáy dải ở 4 trạng thái: {cao_dai:?}");
    assert!(cao_dai.iter().all(|c| (c - cao_dai[0]).abs() < 0.5), "chiều cao dải khác nhau: {cao_dai:?}");
}

#[test]
fn anh_sang_nam_tren_thanh_tren() {
    for (lpt, cn) in [(false, false), (true, true)] {
        let (_p, b, _) = chay(lpt, cn);
        let mo = b.thanh_tren.vi_tri.lay("Mở…").unwrap();
        let vrm = b.thanh_tren.vi_tri.lay("Xuất VRM…").unwrap();
        for t in ["Ánh sáng", "Chỉnh đèn"] {
            let o = b.goc_nhin.vi_tri.lay(t).unwrap_or_else(|| panic!("thiếu {t}"));
            println!("[thanh_tren] {t}: x {:.0}..{:.0} y {:.1} (thanh trên y {:.1}..{:.1})", o.left(), o.right(), o.center().y, mo.top(), mo.bottom());
            assert!(o.center().y >= mo.top() - 2.0 && o.center().y <= mo.bottom() + 2.0, "{t} không nằm trên thanh trên cùng");
            assert!((o.center().y - mo.center().y).abs() <= 3.0, "{t} không canh giữa thanh trên");
            if t == "Chỉnh đèn" {
                assert!(1280.0 - o.right() <= 16.0, "{t} cách mép phải {:.0}", 1280.0 - o.right());
            }
            assert!(!o.intersects(vrm), "{t} đè lên Xuất VRM…");
        }
    }
}

#[test]
fn chu_giai_khong_chiem_dai() {
    let (_p, tat, _) = chay(false, false);
    let (_p, bat, _) = chay(true, false);
    assert!(tat.goc_nhin.vi_tri.lay("Chú giải thang màu").is_none());
    let cg = bat.goc_nhin.vi_tri.lay("Chú giải thang màu").expect("thiếu chú giải");
    println!("[chu_giai] {cg:?}; vùng 3D {:?}", bat.vung_3d);
    assert!(cg.top() >= bat.vung_3d.top(), "chú giải chưa nằm dưới dải");
    assert!(cg.left() >= bat.vung_3d.left() && cg.left() - bat.vung_3d.left() <= 16.0, "chú giải không ở góc trái vùng 3D");
    assert!((tat.vung_3d.top() - bat.vung_3d.top()).abs() < 0.5, "chú giải làm đổi chiều cao dải");
}

#[test]
fn nut_tach_mo_popup() {
    let (mut p, mut b, x) = chay(false, false);
    let o = b.goc_nhin.vi_tri.lay("Tách tam giác").expect("thiếu nút");
    println!("[tach] nút rộng {:.0}", o.width());
    let truoc = p.khung(&mut b, &x, vec![]).so_hinh;
    p.bam(&mut b, &x, o.center());
    let sau = p.khung(&mut b, &x, vec![]).so_hinh;
    assert!(sau > truoc + 5, "bấm nút không mở popup ({truoc} → {sau} hình)");
}

/// [V2] Cửa sổ hẹp: mọi nút của thanh trên và dải không chồng nhau (hộp Ánh sáng nằm trong dải khi hẹp, chừa chỗ khi rộng).
#[test]
fn khong_nut_nao_chong_nhau_khi_hep() {
    for rong in [1280.0, 1100.0, 1000.0, 900.0, 850.0, 700.0, 560.0] {
        let mut p = phien();
        p.rong = rong;
        let x = xem(true, true);
        let mut b = BangBoCuc::default();
        for _ in 0..4 {
            p.khung(&mut b, &x, vec![]);
        }
        let mut cac: Vec<(&str, Rect)> = vec![];
        for t in ["Mở…", "Lưu", "Hoàn tác", "Làm lại", "Xuất GLB…", "Xuất VRM…"] {
            cac.push((t, b.thanh_tren.vi_tri.lay(t).unwrap_or_else(|| panic!("rộng {rong}: thiếu {t}"))));
        }
        for t in TRONG_DAI.iter().chain(["Ánh sáng", "Chỉnh đèn"].iter()) {
            cac.push((t, b.goc_nhin.vi_tri.lay(t).unwrap_or_else(|| panic!("rộng {rong}: thiếu {t}"))));
        }
        for (i, (ta, oa)) in cac.iter().enumerate() {
            assert!(oa.right() <= rong + 0.5, "rộng {rong}: {ta} tràn {oa:?}");
            for (tb, ob) in &cac[i + 1..] {
                assert!(!oa.intersects(*ob), "rộng {rong}: {ta} {oa:?} đè {tb} {ob:?}");
            }
        }
    }
}

/// [N7] Số dòng của dải ở các bề rộng cửa sổ (đo thật, không nới: 1280 → 1 dòng, 1100 / 1000 → 2 dòng) (đếm theo toạ độ y của các nút trong dải; cả bốn trạng thái).
#[test]
fn dai_dem_dong_theo_be_rong() {
    for rong in [1280.0, 1100.0, 1000.0] {
        for (lpt, cn) in [(false, false), (true, true)] {
            let mut p = phien();
            p.rong = rong;
            let x = xem(lpt, cn);
            let mut b = BangBoCuc::default();
            for _ in 0..4 {
                p.khung(&mut b, &x, vec![]);
            }
            let mut ys: Vec<f32> = TRONG_DAI.iter().map(|t| b.goc_nhin.vi_tri.lay(t).unwrap().center().y).collect();
            ys.sort_by(f32::total_cmp);
            let dong = 1 + ys.windows(2).filter(|w| w[1] - w[0] > 4.0).count();
            println!("[dem_dong] rộng {rong} lpt={lpt} tach={cn}: {dong} dòng (y {ys:?})");
            // Số đo thật: một dòng chỉ đạt ở 1280; hẹp hơn dải xuống hai dòng (hộp Ánh sáng nổi ở thanh trên từ 1000 px).
            let mong = if rong >= 1280.0 { 1 } else { 2 };
            assert_eq!(dong, mong, "rộng {rong} lpt={lpt} tach={cn}: dải {dong} dòng");
        }
    }
}
