//! Chạy: chọn góc bàn chân sao cho CỔ CHÂN nằm trong biên bảng giới hạn khớp (gốc lỗi DONG-8.1: hướng bàn chân
//! đặt theo thế giới, ống chân do IK quyết, góc cổ chân = chênh hai hướng không ai ràng buộc).
//!
//! Mỗi khung: bàn chân được xoay thêm Δ quanh trục trái–phải QUANH MỘT ĐIỂM TRÊN BÀN CHÂN — điểm tì đang chịu lực
//! (mũi khi bàn phẳng/đẩy mũi, gót khi đáp gót; pha vung trượt mượt từ mũi sang gót) — nên điểm tì đứng yên (không
//! trượt, không chìm, khoảng chạm/pha bay giữ nguyên). Ngón chân xoay theo Δ·(1 − bám): ngón đang bám đất giữ phẳng.
//! Δ cần (nhỏ nhất, đúng chiều giảm vượt) tìm bằng chia đôi trên CHÍNH IK + phép đo góc khớp (ống chân phụ thuộc vị
//! trí cổ chân, cổ chân phụ thuộc Δ quanh điểm tì). Lượng Δ được làm trơn theo pha (bao các bướu cosin, ≥ Δ cần ở
//! mọi khung) rồi lặp vài vòng tới khi hết vượt; pha bàn phẳng (gót + đế cùng chạm) cố định Δ = 0.

use std::f64::consts::PI;

use xuong_dong::gioi_han::goc_khop;
use xuong_dong::huong::q_sang_d;

use crate::di_bo::dat_nhanh::DatNhanh;
use crate::kieu::{
    bat, dat_chan_khung, diem_de, mui_nghi, quy_dao_buoc, theo_ben, tra_gioi_han, tuy, xoay_ngang, BanChan, Ben, BoKhung,
    ChuyenDong, DichChan, GioiHanKhop, LoiDong, TenVrm, ThamSoBuoc, M3, TRUOC, V3,
};

/// Dự phòng trong biên (độ): đích chia đôi là biên bảng thu hẹp chừng này.
const DU_PHONG: f64 = 0.3;
/// Nửa bề rộng (chu kỳ) bướu cosin làm trơn Δ theo pha.
const NUA_RONG: f64 = 0.20;
/// Δ lớn nhất được thử (độ) và số vòng lặp hiệu chỉnh.
const DELTA_MAX: f64 = 40.0;
const SO_VONG: usize = 4;

/// Số đo bàn chân lúc nghỉ một bên + các khớp được đo: [0] cổ chân (phải vào biên), sau đó gối / ngón (không được
/// vượt THÊM so với chưa chỉnh).
struct Chan {
    khop: Vec<(usize, GioiHanKhop)>,
    co0: V3,
    mui0: V3,
    got0: V3,
    ngon0: Option<V3>,
}

fn chuan_bi(k: &BoKhung, ben: Ben) -> Result<Option<Chan>, LoiDong> {
    let t = theo_ben(ben, TenVrm::LeftFoot);
    let Some(gh) = tra_gioi_han(t) else { return Ok(None) };
    let i_f = bat(k, t)?;
    let mut khop = vec![(i_f, gh)];
    for t in [TenVrm::LeftLowerLeg, TenVrm::LeftToes].map(|t| theo_ben(ben, t)) {
        if let (Some(i), Some(g)) = (tuy(k, t), tra_gioi_han(t)) {
            khop.push((i, g));
        }
    }
    let de = diem_de(k, ben)?;
    let co0 = k.xuong[i_f].nghi.as_dmat4().w_axis.truncate();
    Ok(Some(Chan { khop, co0, mui0: mui_nghi(k, ben)?, got0: de.got.vi_tri, ngon0: de.dau_ngon.map(|d| d.vi_tri) }))
}

/// Trọng số điểm xoay theo pha `u`: (về GÓT so với mũi, về CỔ CHÂN). Chạm bằng mũi [0, c): (0, 0); đáp gót [g, 1):
/// (1, 0); vung: gót tăng trơn, cổ chân sin²(π·s) — giữa pha vung xoay quanh chính cổ chân nên ống chân/gối không đổi.
type TrongSo = (f64, f64);

fn trong_so(u: f64, tb: &ThamSoBuoc) -> TrongSo {
    let (c, g) = (tb.ti_le_cham, 1.0 - tb.dap_got);
    let s = ((u - c) / (g - c)).clamp(0.0, 1.0);
    if u >= g { (1.0, 0.0) } else { (s * s * (3.0 - 2.0 * s), (PI * s).sin().powi(2)) }
}

/// Pha bàn phẳng (gót + đế cùng chạm): Δ phải bằng 0.
pub(crate) fn la_phang(u: f64, tb: &ThamSoBuoc) -> bool {
    u < tb.phang
}

/// Đích khung `f` sau khi xoay thêm `delta` (rad) quanh điểm tì theo pha; nâng nếu điểm thấp nhất bị hạ.
fn dich_xoay(c: &Chan, co: V3, d_ban: M3, d_ngon: M3, delta: f64, w: TrongSo, bam: f64) -> (V3, M3, M3) {
    let diem = |co: V3, db: M3, p: V3| co + db * (p - c.co0);
    let thap = |co: V3, db: M3, dn: M3| {
        let m = diem(co, db, c.mui0);
        let y = m.y.min(diem(co, db, c.got0).y);
        c.ngon0.map_or(y, |n| y.min((m + dn * (n - c.mui0)).y))
    };
    let p = diem(co, d_ban, c.mui0).lerp(diem(co, d_ban, c.got0), w.0).lerp(co, w.1);
    let r = xoay_ngang(delta);
    let mut co2 = p + r * (co - p);
    let (db2, dn2) = (r * d_ban, xoay_ngang(delta * (1.0 - bam)) * d_ngon);
    co2.y += (thap(co, d_ban, d_ngon) - thap(co2, db2, dn2)).max(0.0);
    (co2, db2, dn2)
}

/// Ngữ cảnh chỉnh một bên: khung, bên, số đo chân, đích gốc, bản nháp chuyển động (chỉ khung đang thử bị ghi).
struct NguCanh<'a> {
    k: &'a BoKhung,
    ben: Ben,
    c: &'a Chan,
    d: &'a BanChan,
    nhap: ChuyenDong,
    nhanh: Option<DatNhanh>,
}

impl NguCanh<'_> {
    /// Mức vượt (độ, đã trừ dự phòng) của từng khớp được đo ở khung `f` khi xoay bàn chân `goc` (rad).
    fn tung_khop(&mut self, f: usize, goc: f64, w: TrongSo, bam: f64) -> Result<Vec<f64>, LoiDong> {
        let (c, d) = (self.c, self.d);
        let (co, db, dn) = dich_xoay(c, d.co_chan[f], d.d_ban[f], d.d_ngon[f], goc, w, bam);
        let dich = DichChan { co_chan: co, d_ban: db, d_ngon: Some(dn), huong_goi: TRUOC };
        let nhanh = dich.co_chan.is_finite() && dich.d_ban.is_finite() && dn.is_finite();
        match &mut self.nhanh {
            Some(n) if nhanh => n.dat(&mut self.nhap, f, &dich),
            _ => dat_chan_khung(self.k, &mut self.nhap, self.ben, f, &dich)?,
        }
        Ok(c.khop
            .iter()
            .enumerate()
            .map(|(j, (i, gh))| {
                let g = match &self.nhanh {
                    Some(n) => n.goc(j, *i, f),
                    None => goc_khop(self.k, gh, *i, q_sang_d(self.nhap.xoay[self.nhap.o(f, *i)])),
                };
                let bien = [gh.xoan, gh.gap, gh.dang];
                (0..3).map(|a| (bien[a].0 + DU_PHONG - g[a]).max(g[a] - bien[a].1 + DU_PHONG).max(0.0)).fold(0.0, f64::max)
            })
            .collect())
    }

    /// Vượt tổng ở khung `f`: cổ chân + phần gối/ngón vượt thêm so với `nen` (mức lúc chưa chỉnh).
    fn vuot(&mut self, f: usize, goc: f64, w: TrongSo, bam: f64, nen: &[f64]) -> Result<f64, LoiDong> {
        let v = self.tung_khop(f, goc, w, bam)?;
        Ok(v.iter().zip(nen).skip(1).fold(v[0], |m, (x, n)| m.max(x - n)))
    }

    /// Δ thêm (rad) nhỏ nhất, cùng chiều giảm vượt, để khung `f` hết vượt (tính từ `goc` đã có). Không tìm được →
    /// Δ lớn nhất còn vượt trong tầm thử (vòng sau / kiểm sẽ thấy).
    fn delta_can(&mut self, f: usize, goc: f64, w: TrongSo, bam: f64, nen: &[f64]) -> Result<f64, LoiDong> {
        let mut v = |x: f64| self.vuot(f, goc + x, w, bam, nen);
        if v(0.0)? <= 0.0 {
            return Ok(0.0);
        }
        let h = 0.5f64.to_radians();
        let s = if v(h)? <= v(-h)? { 1.0 } else { -1.0 };
        let (mut lo, mut hi) = (0.0, h);
        while v(s * hi)? > 0.0 {
            lo = hi;
            hi *= 2.0;
            if hi > DELTA_MAX.to_radians() {
                return Ok(s * lo);
            }
        }
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if v(s * m)? > 0.0 { lo = m } else { hi = m }
        }
        Ok(s * hi)
    }
}

/// Bao trơn theo pha (vòng lặp) của nhu cầu `can` (cùng dấu): max các bướu cosin nửa rộng `NUA_RONG`, ≥ `can`.
fn bao_tron(u: &[f64], can: &[f64]) -> Vec<f64> {
    u.iter()
        .map(|&ui| {
            can.iter().zip(u).filter(|(x, _)| **x != 0.0).fold(0.0f64, |m, (&x, &uj)| {
                let d = (ui - uj).rem_euclid(1.0);
                let d = d.min(1.0 - d) / NUA_RONG;
                let k = if d < 1.0 { 0.5 * (1.0 + (PI * d).cos()) } else { 0.0 };
                if x > 0.0 { m.max(x * k) } else { m.min(x * k) }
            })
        })
        .collect()
}

/// Chỉnh đích bàn chân `d` (cổ chân + hướng bàn/ngón) bên `ben` theo pha chu kỳ `t`, để cổ chân trong biên. `cd` đã
/// có hông/thân cuối cùng (chỉ đọc; đo trên bản nháp).
pub fn chinh_co_chan(k: &BoKhung, cd: &ChuyenDong, ben: Ben, d: &mut BanChan, t: &[f64], tb: &ThamSoBuoc) -> Result<(), LoiDong> {
    let Some(c) = chuan_bi(k, ben)? else { return Ok(()) };
    let u: Vec<f64> = t.iter().map(|&t| crate::di_bo::chan::pha_ben(ben, t).rem_euclid(1.0)).collect();
    let bam = quy_dao_buoc(&u, 1.0, V3::ZERO, tb).bam;
    let w: Vec<TrongSo> = u.iter().map(|&u| trong_so(u, tb)).collect();
    let nhanh = DatNhanh::moi(k, cd, ben, &c.khop);
    let mut nc = NguCanh { k, ben, c: &c, d, nhap: cd.clone(), nhanh };
    let nen: Vec<Vec<f64>> = (0..u.len()).map(|f| nc.tung_khop(f, 0.0, w[f], bam[f])).collect::<Result<_, _>>()?;
    let mut goc = vec![0.0; u.len()];
    for _ in 0..SO_VONG {
        let mut can = vec![0.0; u.len()];
        for f in 0..u.len() {
            can[f] = nc.delta_can(f, goc[f], w[f], bam[f], &nen[f])?;
        }
        if can.iter().all(|&x| x == 0.0) {
            break;
        }
        let (duong, am): (Vec<f64>, Vec<f64>) = can.iter().map(|&x| (x.max(0.0), x.min(0.0))).unzip();
        let (bd, ba) = (bao_tron(&u, &duong), bao_tron(&u, &am));
        for f in 0..u.len() {
            goc[f] = if la_phang(u[f], tb) { 0.0 } else { goc[f] + bd[f] + ba[f] };
        }
    }
    for f in 0..u.len() {
        let (co, db, dn) = dich_xoay(&c, d.co_chan[f], d.d_ban[f], d.d_ngon[f], goc[f], w[f], bam[f]);
        (d.co_chan[f], d.d_ban[f], d.d_ngon[f]) = (co, db, dn);
    }
    Ok(())
}
