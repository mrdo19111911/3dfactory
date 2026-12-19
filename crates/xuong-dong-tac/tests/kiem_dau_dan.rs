//! Kiểm độc lập DONG-4.4 (đợt 6): liệt kê tổ hợp nào đầu dẫn < 2 khung sau khi nhin.rs đổi (giãn thời gian).
use xuong_dong::gia::khung_gia;
use xuong_dong::huong::xoay_nghi;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_tac::kieu::*;
use xuong_dong_tac::quay_nguoi::quay_nguoi;

fn yaw(k: &BoKhung, cd: &ChuyenDong, t: TenVrm) -> Vec<f64> {
    let i = k.vrm_xuong(t).unwrap();
    let r0 = xoay_nghi(k, i);
    let mut ra: Vec<f64> = vec![];
    for f in 0..cd.so_khung {
        let v = M3::from_mat4(the_gioi_d(k, cd, f)[i]) * r0.transpose() * TRUOC;
        let mut y = v.x.atan2(v.z).to_degrees();
        if let Some(&p) = ra.last() { y += ((p - y) / 360.0).round() * 360.0; }
        ra.push(y);
    }
    ra
}
fn qua(y: &[f64], g: f64) -> usize { y.iter().position(|v| v.abs() >= g.abs() * 0.5 - 1e-9 && v.signum() == g.signum()).unwrap_or(0) }

#[test]
fn liet_ke_dau_dan() {
    let mut xau = vec![];
    let mut n = 0;
    for fps in [24.0, 30.0, 60.0] {
        for goc in [180.0, -180.0, 135.0, 90.0, -90.0, 45.0, 10.0] {
            for giay in [0.6, 0.8, 1.0, 1.5, 4.0] {
                for buoc in [1.0, 3.0, 6.0] {
                    let k = khung_gia(0, true, &[]);
                    let ra = quay_nguoi(&k, &ThamSo::moi(fps).dat("goc", goc).dat("so_buoc", buoc).dat("giay", giay)).unwrap();
                    let (h, d) = (yaw(&k, &ra.cd, TenVrm::Hips), yaw(&k, &ra.cd, TenVrm::Head));
                    let dan = qua(&h, goc) as i64 - qua(&d, goc) as i64;
                    n += 1;
                    if !(2..=6).contains(&dan) { xau.push(format!("fps{fps} goc{goc} giay{giay} buoc{buoc}: {dan} (F={})", ra.cd.so_khung)); }
                }
            }
        }
    }
    println!("{n} to hop, {} co dau dan ngoai 2-6:", xau.len());
    for x in &xau { println!("  {x}"); }
}

/// Meta `giay_xin` / `giay_thuc` đúng ở nhiều tổ hợp (giay, góc, fps): giay_xin = giay xin (chuỗi số), giay_thuc = (F − 1)/fps,
/// clip dài hơn giay xin ⇔ giay_thuc > giay_xin; và clip thực không NGẮN hơn giay xin quá 1 khung.
#[test]
fn meta_giay_xin_giay_thuc_nhieu_to_hop() {
    let k = khung_gia(0, true, &[]);
    for (goc, giay, fps) in [(180.0, 0.6, 30.0), (135.0, 0.8, 24.0), (90.0, 3.0, 60.0), (-180.0, 0.6, 120.0), (45.0, 1.5, 30.0), (180.0, 4.0, 30.0)] {
        let ra = quay_nguoi(&k, &ThamSo::moi(fps).dat("goc", goc).dat("giay", giay)).unwrap();
        let doc = |kh: &str| ra.cd.meta.get(kh).unwrap_or_else(|| panic!("thiếu {kh}")).parse::<f64>().unwrap();
        let thuc = (ra.cd.so_khung - 1) as f64 / fps;
        println!("goc {goc} giay {giay} fps {fps}: giay_xin {} giay_thuc {} (tính lại {thuc}) F={}", doc("giay_xin"), doc("giay_thuc"), ra.cd.so_khung);
        assert_eq!(doc("giay_xin"), giay);
        assert!((doc("giay_thuc") - thuc).abs() < 1e-9);
        assert!(doc("giay_thuc") >= giay - 1.0 / fps - 1e-9, "clip ngắn hơn giay xin quá 1 khung");
    }
}
