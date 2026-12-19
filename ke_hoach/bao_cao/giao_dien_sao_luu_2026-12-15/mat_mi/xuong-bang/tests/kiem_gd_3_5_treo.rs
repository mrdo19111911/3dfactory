//! Tái hiện treo dòng thời gian khi dai gần f32::MAX và đã phóng: vòng vẽ vạch chia `while t <= dau + tam` không kết
//! thúc khi dau + tam tràn thành vô cực (t cộng mãi vẫn vô cực). Có bộ canh 10 s: quá hạn thì thoát tiến trình.
mod chung;
use chung::*;
use std::sync::mpsc;
use std::time::Duration;
use xuong_bang::dong_thoi_gian::BangDongThoiGian;
use xuong_bang::kieu::*;
use xuong_bang::thoi_gian::CuaSo;

#[test]
fn dai_gan_f32_max_da_phong_khong_treo() {
    for dai in [1e30f32, 1e38, 3.0e38, f32::MAX] {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let xem = XemDongThoiGian { dai, giay: 0.5, fps: 30.0, dang_phat: false, khoa: vec![], lap: None };
            let (mut p, mut b) = (Phien::moi(1000.0, 400.0), BangDongThoiGian::default());
            for phong in [1.0f32, 1.1, 1.37, 2.0, 3.0, 7.7, 16.0, 64.0] {
                for ty_le in [0.0f32, 0.3, 0.5, 0.999, 1.0] {
                    let mut cs = CuaSo { dau: 0.0, phong };
                    cs.dau = (dai - cs.tam(dai)) * ty_le;
                    b.cua_so = cs;
                    if std::env::var_os("KIEM_VET").is_some() { println!("dai {dai:e} phong {phong} dau {:e}", cs.dau); }
                    p.khung(&mut b, &xem, vec![]);
                }
            }
            let _ = tx.send(());
        });
        if rx.recv_timeout(Duration::from_secs(10)).is_err() {
            println!("[GD-3.5] TREO: dai = {dai:e} → vòng vạch chia không kết thúc (thoát tiến trình)");
            std::process::exit(101);
        }
        println!("[GD-3.5] dai = {dai:e}: 40 cửa sổ nhìn vẽ xong");
    }
}

/// Cùng kịch bản với `du_lieu_xau` của kiem_gd_3_5 nhưng dai = f32::MAX: kéo + phóng (Event::Zoom) + bấm các nút.
#[test]
fn dai_max_keo_phong_bam_nut_khong_treo() {
    use egui::{pos2, Event};
    use xuong_bang::chay_thu::{bam, keo};
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut s = 7u64;
        let mut f = move || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 40) as f32) / (1u64 << 24) as f32
        };
        for giay in [0.0f32, 0.001, 1.0, 1e30] {
            for lan in 0..6 {
                let xem = XemDongThoiGian { dai: f32::MAX, giay, fps: 30.0, dang_phat: lan % 2 == 0, khoa: vec![giay, f32::NAN, -1.0, 1e30, f32::MAX], lap: Some((giay, f32::MAX)) };
                let (mut p, mut b) = (Phien::moi(1000.0, 400.0), BangDongThoiGian::default());
                p.khung(&mut b, &xem, vec![]);
                let o = b.o_thanh;
                let y = o.center().y;
                let mut sk = keo(pos2(o.left() + f() * o.width(), y), pos2(o.left() + f() * o.width(), y), 3);
                sk.push(vec![Event::Zoom(1.0 + f())]);
                println!("kéo+zoom giay {giay:e} lần {lan}");
                let mut xem = xem;
                for ev in sk {
                    let kq = p.khung(&mut b, &xem, ev);
                    for l in &kq.lenh {
                        match l { Lenh::DatGiay(t) => xem.giay = *t, Lenh::Phat(v) => xem.dang_phat = *v, _ => {} }
                    }
                }
                println!("  giay sau kéo {:e} dau {:e} phong {}", xem.giay, b.cua_so.dau, b.cua_so.phong);
                for k in ["Phóng to", "Thu nhỏ", "Vừa", "Khoá trước", "Khoá sau", "Phát"] {
                    if let Some(o) = b.vi_tri.lay(k) {
                        println!("  nút {k} phong {}", b.cua_so.phong);
                        for ev in bam(o.center()) {
                            let kq = p.khung(&mut b, &xem, ev);
                            for l in &kq.lenh {
                                match l { Lenh::DatGiay(t) => xem.giay = *t, Lenh::Phat(v) => xem.dang_phat = *v, _ => {} }
                            }
                        }
                    }
                }
            }
        }
        let _ = tx.send(());
    });
    if rx.recv_timeout(Duration::from_secs(20)).is_err() {
        println!("[GD-3.5] TREO: dai = f32::MAX, kéo/phóng/bấm nút → không kết thúc sau 20 s (thoát tiến trình)");
        std::process::exit(101);
    }
}
