//! Dùng chung cho các test kiểm DONG-8.1 (người kiểm độc lập): phá thử đo/kẹp bản lề trên MỘT khung bất kỳ.
#![allow(dead_code)]

use xuong_dong::gioi_han::ban_le::ban_le_nghi;
use xuong_dong::gioi_han::{goc_khop_voi, thu_kep_xuong_voi, thu_kiem_xuong_voi, truc_khop_d, TuyChonDo};
use xuong_dong::kieu::*;
use xuong_dong::xoay_tg::q_the_gioi_thuan;

pub const MOI: TuyChonDo = TuyChonDo::HINH_HOC;
pub const CU: TuyChonDo = TuyChonDo::CU;

/// xorshift64 → [−1, 1).
pub struct Ngau(pub u64);
impl Ngau {
    pub fn so(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
    pub fn q(&mut self, max_rad: f64) -> Q {
        let v = V3::new(self.so(), self.so(), self.so());
        q_truc(if v.length() < 1e-3 { V3::X } else { v.normalize() }, self.so().abs() * max_rad)
    }
}

/// Một khớp bản lề của khung với hình học nghỉ (theo đúng định nghĩa của code: n, g0 có dấu độ).
pub struct BanLe {
    pub t: TenVrm,
    pub i: usize,
    pub n: V3,
    pub d: V3,
    pub g0: f64,
    pub gh: GioiHanKhop,
}

pub fn cac_ban_le(k: &BoKhung) -> Vec<BanLe> {
    let mut ra = Vec::new();
    for t in [TenVrm::LeftLowerArm, TenVrm::RightLowerArm, TenVrm::LeftLowerLeg, TenVrm::RightLowerLeg] {
        let Some(i) = k.vrm_xuong(t) else { continue };
        let Some(c) = k.xuong[i].cha else { continue };
        let (u, d) = (xoay_nghi(k, c).y_axis.normalize(), xoay_nghi(k, i).y_axis.normalize());
        let Some((n, g0)) = ban_le_nghi(u, d, truc_khop_d(d, t).gap) else { continue };
        ra.push(BanLe { t, i, n, d, g0: g0.to_degrees(), gh: tra_gioi_han(t).unwrap() });
    }
    ra
}

pub fn ve(k: &BoKhung, bl: &BanLe, w: Q) -> Q {
    q_the_gioi_thuan(xoay_nghi(k, bl.i), w)
}

pub fn vuot(k: &BoKhung, bl: &BanLe, q: Q) -> f64 {
    thu_kiem_xuong_voi(k, &bl.gh, bl.i, q, MOI).unwrap()
}

fn gan(v: f64, mong: f64, dung_sai: f64, ten: &str) {
    assert!((v - mong).abs() <= dung_sai, "{ten}: được {v}, mong {mong}");
}

/// Phá thử (i)–(iv) trên mọi bản lề có |g0| ≥ 15° (s = 1, đo hoàn toàn theo trục thật). In bảng; trả số ca bắt đúng.
pub fn pha_thu(k: &BoKhung, nhan: &str) -> usize {
    let mut so = 0;
    for bl in cac_ban_le(k) {
        let ten = format!("{nhan}/{:?} g0={:+.2}", bl.t, bl.g0);
        let m = bl.d.cross(bl.n).normalize();
        let gap = |alpha: f64| ve(k, &bl, q_truc(bl.n, (alpha - bl.g0).to_radians()));
        let (gmin, gmax, xmax) = (bl.gh.gap.0, bl.gh.gap.1, bl.gh.xoan.1);
        let (v_du, v_qua, v_bien) = (vuot(k, &bl, gap(-15.0)), vuot(k, &bl, gap(gmax + 10.0)), vuot(k, &bl, gap(gmax)));
        let ng = ve(k, &bl, q_truc(m, 20f64.to_radians()));
        let (v_ng, goc_ng) = (vuot(k, &bl, ng), goc_khop_voi(k, &bl.gh, bl.i, ng, MOI));
        let ng_tru = vuot(k, &bl, ve(k, &bl, q_truc(m, -20f64.to_radians())));
        let hon = ve(k, &bl, q_truc(bl.n, (90.0 - bl.g0).to_radians()) * q_truc(m, 20f64.to_radians()));
        let (v_hon, goc_hon) = (vuot(k, &bl, hon), goc_khop_voi(k, &bl.gh, bl.i, hon, MOI));
        let xoan = |t: f64| vuot(k, &bl, ve(k, &bl, q_truc(bl.d, t.to_radians())));
        let (x100, x_am, x79) = (xoan(xmax + 20.0), xoan(-xmax - 20.0), xoan(xmax - 1.0));
        let x_gap = vuot(k, &bl, ve(k, &bl, q_truc(bl.n, (90.0 - bl.g0).to_radians()) * q_truc(bl.d, (xmax + 20.0).to_radians())));
        println!(
            "[{ten}] duỗi-15→{v_du:.3} | gập160→{v_qua:.3} | gập150→{v_bien:.1e} | ngang+20→{v_ng:.3} (dạng {:+.3}, gập {:+.3}) ngang-20→{ng_tru:.3} | ngang20+gập90→{v_hon:.3} (dạng {:+.3} gập {:+.3}) | xoắn100→{x100:.3} -100→{x_am:.3} 79→{x79:.1e} xoắn100+gập90→{x_gap:.3}",
            goc_ng[2], goc_ng[1], goc_hon[2], goc_hon[1]
        );
        let base = vuot(k, &bl, Q::IDENTITY); // khung nghỉ duỗi quá sẵn → mọi ca xoắn/ngang thừa hưởng
        if bl.g0.abs() < 15.0 {
            println!("   (|g0| < 15°: vùng trộn/nhánh cũ, không khẳng định số)");
            continue;
        }
        gan(v_du, gmin - (-15.0), 1e-6, &format!("{ten} duỗi quá −15°"));
        // delta = gmax + 10 − g0 ≥ 180° thì w đổi dấu (swing 180° không phân biệt ±): không khẳng định.
        if gmax + 10.0 - bl.g0 < 179.0 {
            gan(v_qua, 10.0, 1e-6, &format!("{ten} gập biên + 10°"));
        } else {
            println!("   (delta ≥ 180°: gập biên+10 lật dấu, đo {v_qua:.1})");
        }
        assert!(v_bien <= 1e-6, "{ten} gập 150 (biên) phải trong giới hạn: {v_bien}");
        gan(goc_ng[2].abs(), 20.0, 1e-6, &format!("{ten} dạng khi bẻ ngang 20°"));
        gan(v_ng, 15.0f64.max(base), 1e-6, &format!("{ten} vượt khi bẻ ngang +20°"));
        gan(ng_tru, 15.0f64.max(base), 1e-6, &format!("{ten} vượt khi bẻ ngang −20°"));
        assert!(v_hon >= 10.0, "{ten} ngang 20 + gập 90: vượt {v_hon} phải ≥ 10");
        gan(x100, 20.0f64.max(base), 1e-6, &format!("{ten} xoắn 100°"));
        gan(x_am, 20.0f64.max(base), 1e-6, &format!("{ten} xoắn −100°"));
        assert!(x79 <= base + 1e-6, "{ten} xoắn 79 phải trong giới hạn");
        gan(x_gap, 20.0, 1e-6, &format!("{ten} xoắn 100 + gập 90"));
        so += 7;
    }
    so
}

/// Kẹp rồi đo lại nằm trong biên; kẹp hai lần không đổi; trong giới hạn thì giữ nguyên bit. Trả số ca.
pub fn kep_thu(k: &BoKhung, nhan: &str, hat: u64, so_ca: usize) -> usize {
    let mut r = Ngau(0xC0FFEE ^ hat.wrapping_mul(0x9E3779B97F4A7C15 | 1));
    let (mut max_sau, mut max_lap, mut so_giu) = (0.0f64, 0.0f64, 0usize);
    for bl in cac_ban_le(k) {
        for _ in 0..so_ca {
            // nửa số ca: quay thế giới bất kỳ; nửa kia: gập quanh n thật ± nhiễu (sát biên)
            let w = if r.so() < 0.0 {
                r.q(3.0)
            } else {
                q_truc(bl.n, (r.so() * 120.0 + 60.0 - bl.g0).to_radians()) * r.q(0.3)
            };
            let q = ve(k, &bl, w);
            let kq = thu_kep_xuong_voi(k, &bl.gh, bl.i, q, MOI).unwrap();
            let v_sau = vuot(k, &bl, kq);
            max_sau = max_sau.max(v_sau);
            let kq2 = thu_kep_xuong_voi(k, &bl.gh, bl.i, kq, MOI).unwrap();
            max_lap = max_lap.max((kq.dot(kq2).abs() - 1.0).abs());
            if vuot(k, &bl, q) <= 1e-10 {
                assert_eq!([q.x, q.y, q.z, q.w].map(f64::to_bits), [kq.x, kq.y, kq.z, kq.w].map(f64::to_bits));
                so_giu += 1;
            }
        }
    }
    println!("[{nhan}] kẹp: vượt sau kẹp max {max_sau:.2e}°; |dot|−1 lần 2 max {max_lap:.2e}; {so_giu} ca trong giới hạn giữ nguyên bit");
    assert!(max_sau <= 1e-9, "{nhan}: sau kẹp còn vượt {max_sau}");
    assert!(max_lap <= 1e-12, "{nhan}: kẹp lần 2 đổi {max_lap}");
    so_ca * cac_ban_le(k).len()
}
