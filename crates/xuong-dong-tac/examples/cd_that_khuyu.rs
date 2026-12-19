//! CHẨN ĐOÁN DONG-8.1 (LowerArm vượt giới hạn trên khung thật).
//! `cargo run -q -p xuong-dong-tac --offline --example cd_that_khuyu`
//!
//! In cho khung giả và khung thật (hạ tay 0° và 45°): góc gập khuỷu nghỉ, phân rã `phan_ra` (λ0, φ0, g0), xoay nghỉ
//! cục bộ của LowerArm so với UpperArm, góc (xoắn, gập, dạng) mà `gioi_han` đo ở khung 0 của đứng nghỉ, và phân rã
//! phép quay `q_gap_phan_ra` thành phần gập (quanh f) và phần lệch ngang (quanh v).

use std::path::{Path, PathBuf};
use xuong_dong::gia::khung_gia;
use xuong_dong::gioi_han::{goc_the_gioi, truc_khop, vuot_thanh_phan};
use xuong_dong::gioi_han_bang::tra_gioi_han;
use xuong_dong::huong::{dau_nghi, q_sang_d, q_truc, xoay_nghi, TRUOC};
use xuong_dong::khop::{goc_gap_nghi, phan_ra, q_gap_phan_ra};
use xuong_dong_tac::dang_ky::danh_sach;
use xuong_dong_tac::kieu::{Ben, ThamSo, TenVrm, Q, V3};
use xuong_kieu::kieu::{BoKhung, TuyChonDung};
use xuong_nguon::dung::tu_newcharmorph;

fn goc_du_an() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..")
}

fn khung_that(ha: f32) -> BoKhung {
    let goc = goc_du_an();
    let nv = xuong_nguon::doc_ncm::nap(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp antonia_e");
    let ts = xuong_nguon::tham_so::nap(&goc.join("newcharmorph/du_lieu/tham_so_makima.json")).expect("tham số");
    tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: ha, so_xuong_moi_dinh: 0 }).expect("dựng").nv.khung
}

fn deg(x: f64) -> f64 {
    x.to_degrees()
}

fn v3s(v: V3) -> String {
    format!("({:+.3}, {:+.3}, {:+.3})", v.x, v.y, v.z)
}

fn ten_b(ben: Ben, t: TenVrm) -> TenVrm {
    xuong_dong::tra_xuong::theo_ben(ben, t)
}

/// Độ lệch thế giới w của LowerArm từ q cục bộ (như `gioi_han::sang_the_gioi`).
fn sang_tg(k: &BoKhung, i: usize, q: Q) -> Q {
    let v = xoay_nghi(k, i) * V3::new(q.x, q.y, q.z);
    Q::from_xyzw(v.x, v.y, v.z, q.w).normalize()
}

fn in_goc(nhan: &str, g: [f64; 3], gh: &xuong_dong::kieu::GioiHanKhop) {
    let v = vuot_thanh_phan(gh, g);
    println!(
        "      {nhan:<26} xoắn {:+8.2} gập {:+8.2} dạng {:+8.2} | vượt [{:.2}, {:.2}, {:.2}] (bảng xoắn {:?} gập {:?} dạng {:?})",
        g[0], g[1], g[2], v[0], v[1], v[2], gh.xoan, gh.gap, gh.dang
    );
}

fn chan_doan(ten_khung: &str, k: &BoKhung) {
    println!("\n=== {ten_khung}: {} xương ===", k.so_xuong());
    let cd_nghi = danh_sach().into_iter().find(|b| b.ten() == "dung_nghi").expect("dung_nghi").sinh(k, &ThamSo::moi(30.0));
    for ben in [Ben::Trai, Ben::Phai] {
        let b = |t| k.vrm_xuong(ten_b(ben, t)).expect("xương tay");
        let (tren, giua, duoi) = (b(TenVrm::LeftUpperArm), b(TenVrm::LeftLowerArm), b(TenVrm::LeftHand));
        let gh = tra_gioi_han(ten_b(ben, TenVrm::LeftLowerArm)).expect("bảng");
        let (a, m, c) = (dau_nghi(k, tren), dau_nghi(k, giua), dau_nghi(k, duoi));
        println!("  [{ben:?}] đầu UpperArm {} LowerArm {} Hand {}", v3s(a), v3s(m), v3s(c));
        let duoi_ua = a + xoay_nghi(k, tren).y_axis * k.xuong[tren].dai as f64;
        let duoi_la = m + xoay_nghi(k, giua).y_axis * k.xuong[giua].dai as f64;
        println!(
            "      đuôi UpperArm lệch đầu LowerArm {:.4} m; đuôi LowerArm lệch đầu Hand {:.4} m",
            (duoi_ua - m).length(),
            (duoi_la - c).length()
        );
        println!("      góc gập khuỷu NGHỈ (đầu→đầu) = {:.2}°", deg(goc_gap_nghi(k, tren, giua, duoi)));
        let (yu, yl) = (xoay_nghi(k, tren).y_axis, xoay_nghi(k, giua).y_axis);
        println!("      góc giữa trục Y nghỉ UpperArm và LowerArm = {:.2}°", deg(yu.angle_between(yl)));
        // Xoay nghỉ cục bộ LowerArm so với cha.
        let l0 = xoay_nghi(k, tren).transpose() * xoay_nghi(k, giua);
        let (ax, an) = Q::from_mat3(&l0).normalize().to_axis_angle();
        println!("      xoay nghỉ cục bộ LowerArm/UpperArm: {:.2}° quanh {} (hệ UpperArm)", deg(an), v3s(ax));
        let pr = match phan_ra(k, tren, giua, duoi, TRUOC) {
            Ok(p) => p,
            Err(e) => {
                println!("      phan_ra lỗi: {e}");
                continue;
            }
        };
        println!(
            "      phan_ra(TRUOC): λ0 (lệch ngang) {:+.2}°, φ0 (gập quanh f) {:+.2}°, g0 {:.2}°; f {} v {}",
            deg(pr.lam0), deg(pr.phi0), deg(pr.g0), v3s(pr.f), v3s(pr.v)
        );
        let tr = truc_khop(k, giua, gh.ten);
        println!("      trục đo gioi_han: xoắn {} gập {} dạng {}", v3s(tr.xoan), v3s(tr.gap), v3s(tr.dang));
        println!("      |f·gập| = {:.3}, |v·dạng| = {:.3}", pr.f.dot(tr.gap).abs(), pr.v.dot(tr.dang).abs());
        for khuyu in [0.0f64, 12.0, 16.0] {
            let a_r = khuyu.to_radians();
            in_goc(&format!("q_gap α={khuyu}° lech=0"), goc_the_gioi(q_gap_phan_ra(&pr, a_r, 0.0), &tr), &gh);
            in_goc(&format!("q_gap α={khuyu}° lech=1"), goc_the_gioi(q_gap_phan_ra(&pr, a_r, 1.0), &tr), &gh);
        }
        in_goc("chỉ q(v, λ0) (bỏ lệch)", goc_the_gioi(q_truc(pr.v, pr.lam0), &tr), &gh);
        in_goc("chỉ q(f, 12°−φ0) (gập)", goc_the_gioi(q_truc(pr.f, 12f64.to_radians() - pr.phi0), &tr), &gh);
        // thu_bien_do khuyu: q(f, φ_max − φ0), góc tuyệt đối 140°.
        let phi_max = (140f64.to_radians().cos() / pr.lam0.cos()).clamp(-1.0, 1.0).acos();
        in_goc("thu_bien_do khuỷu 140°", goc_the_gioi(q_truc(pr.f, phi_max - pr.phi0), &tr), &gh);
        // ĐỀ XUẤT: trục bản lề thật n = u×w (nghỉ), gập TUYỆT ĐỐI = g0 + xoay quanh n.
        let (u, w) = ((m - a).normalize(), (c - m).normalize());
        if let Some(n) = u.cross(w).try_normalize() {
            let tr_n = xuong_dong::gioi_han::TrucKhop { xoan: tr.xoan, gap: n, dang: tr.xoan.cross(n) };
            for alpha in [0.0f64, 12.0, 140.0] {
                let q = q_truc(n, alpha.to_radians() - pr.g0);
                let mut g = goc_the_gioi(q, &tr_n);
                g[1] += deg(pr.g0);
                in_goc(&format!("ĐX bản lề n, α={alpha}° (tuyệt đối)"), g, &gh);
                in_goc(&format!("  cùng q, đo HIỆN TẠI"), goc_the_gioi(q, &tr), &gh);
            }
            println!("      góc giữa n và trục gập đo hiện tại = {:.2}°", deg(n.angle_between(tr.gap)));
        }
        match &cd_nghi {
            Ok(ra) => {
                let q = q_sang_d(ra.cd.xoay[ra.cd.o(0, giua)]);
                in_goc("đứng nghỉ khung 0 (thật)", goc_the_gioi(sang_tg(k, giua, q), &tr), &gh);
            }
            Err(e) => println!("      đứng nghỉ lỗi: {e}"),
        }
    }
}

fn main() {
    chan_doan("KHUNG GIẢ (hạt 0, có ngón)", &khung_gia(0, true, &[]));
    for ha in [0.0f32, 45.0] {
        chan_doan(&format!("KHUNG THẬT antonia_e, hạ tay {ha}°"), &khung_that(ha));
    }
}
