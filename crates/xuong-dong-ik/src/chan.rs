//! Đặt chân theo đích cổ chân thế giới: đùi / ống chân / bàn / ngón. Port `dat_chan` của `_dong_chan.py`
//! (md5 7b29da87…): IK hai đoạn từ khớp háng ĐÃ xoay/dời, hệ đoạn (u, n, u×n) dựng từ pháp tuyến mặt phẳng
//! gập gối nên độ lệch thế giới không phụ thuộc roll của xương. Tính f64, ghi f32 vào `cd` qua `dat_delta`.

use crate::hai_doan::ik_hai_doan;
use crate::kieu::{Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, M3, V3};
use xuong_dong::huong::{dau_nghi, don_vi, huong, LEN, TRAI, TRUOC};
use xuong_dong::tra_xuong::theo_ben;
use xuong_dong::xoay_tg::{dat_delta, the_gioi_d};

/// Đặt chân bên `ben` để cổ chân tới `co_chan[f]` mọi khung (dài = cd.so_khung); gối chìa về TRUOC.
/// `d_ban`/`d_ngon`: độ lệch thế giới bàn/ngón theo khung (None = đơn vị / theo bàn). Thiếu xương → `ThieuXuong`.
pub fn dat_chan(
    k: &BoKhung,
    cd: &mut ChuyenDong,
    ben: Ben,
    co_chan: &[V3],
    d_ban: Option<&[M3]>,
    d_ngon: Option<&[M3]>,
) -> Result<(), LoiDong> {
    dat_chan_goi(k, cd, ben, co_chan, d_ban, d_ngon, TRUOC)
}

/// Xương chân một bên + số đo nghỉ dùng mọi khung.
struct Chan {
    i_u: usize,
    i_l: usize,
    i_f: usize,
    i_t: Option<usize>,
    dai1: f64,
    dai2: f64,
    /// Hệ nghỉ đùi / ống chân: (u0, n0⊥u0, u0×n0) — lấy chuyển vị khi nhân.
    he_u0: M3,
    he_v0: M3,
}

/// Hệ trực chuẩn (cột): hướng đoạn u, pháp tuyến mặt gập n, u × n (`_he` Python).
fn he(u: V3, n: V3) -> M3 {
    M3::from_cols(u, n, u.cross(n))
}

/// Phần của n vuông góc u, chuẩn hoá (`_vuong` Python, không dự phòng).
fn vuong(n: V3, u: V3) -> V3 {
    don_vi(n - n.dot(u) * u, None)
}

fn bat(k: &BoKhung, ben: Ben, t: TenVrm) -> Result<usize, LoiDong> {
    let t = theo_ben(ben, t);
    k.vrm_xuong(t).ok_or_else(|| LoiDong::ThieuXuong(vec![t]))
}

fn chuan_bi(k: &BoKhung, ben: Ben) -> Result<Chan, LoiDong> {
    let mut thieu = Vec::new();
    for t in [TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, TenVrm::LeftFoot] {
        if let Err(LoiDong::ThieuXuong(mut v)) = bat(k, ben, t) {
            thieu.append(&mut v);
        }
    }
    if !thieu.is_empty() {
        return Err(LoiDong::ThieuXuong(thieu));
    }
    let (i_u, i_l, i_f) = (bat(k, ben, TenVrm::LeftUpperLeg)?, bat(k, ben, TenVrm::LeftLowerLeg)?, bat(k, ben, TenVrm::LeftFoot)?);
    let i_t = k.vrm_xuong(theo_ben(ben, TenVrm::LeftToes));
    let (hong0, goi0, co0) = (dau_nghi(k, i_u), dau_nghi(k, i_l), dau_nghi(k, i_f));
    let (dai1, dai2) = ((goi0 - hong0).length(), (co0 - goi0).length());
    if !(dai1 > 1e-9 && dai2 > 1e-9 && (hong0 - co0).cross(TRUOC).length() > 1e-9) {
        return Err(LoiDong::NgoaiTam(format!("dat_chan: chân {ben:?} suy biến (đùi {dai1} m, ống {dai2} m)")));
    }
    let n0 = don_vi(huong(hong0, co0).cross(TRUOC), None);
    let (u0, v0) = (huong(hong0, goi0), huong(goi0, co0));
    Ok(Chan { i_u, i_l, i_f, i_t, dai1, dai2, he_u0: he(u0, vuong(n0, u0)), he_v0: he(v0, vuong(n0, v0)) })
}

/// Kiểm độ dài và tính hữu hạn của đầu vào (NaN không lặng lẽ thành số đẹp).
fn kiem_vao(cd: &ChuyenDong, k: &BoKhung, co_chan: &[V3], d_ban: Option<&[M3]>, d_ngon: Option<&[M3]>) -> Result<(), LoiDong> {
    let f = cd.so_khung;
    if cd.so_xuong != k.so_xuong() || cd.xoay.len() < f * cd.so_xuong || cd.tinh_tien.len() < f * cd.so_xuong {
        return Err(LoiDong::ThamSoSai(format!("dat_chan: chuyển động {} xương ≠ khung {} xương", cd.so_xuong, k.so_xuong())));
    }
    if co_chan.len() != f || d_ban.is_some_and(|d| d.len() != f) || d_ngon.is_some_and(|d| d.len() != f) {
        return Err(LoiDong::ThamSoSai(format!("dat_chan: số đích khác số khung {f}")));
    }
    if !co_chan.iter().all(|p| p.is_finite()) {
        return Err(LoiDong::ThamSoSai("dat_chan: đích cổ chân có NaN/vô cực".into()));
    }
    let huu_han = |d: Option<&[M3]>| d.is_none_or(|d| d.iter().all(|m| m.is_finite()));
    if !huu_han(d_ban) || !huu_han(d_ngon) {
        return Err(LoiDong::ThamSoSai("dat_chan: D_ban/D_ngon có NaN/vô cực".into()));
    }
    Ok(())
}

/// Đích của MỘT khung cho `dat_chan_khung`: cổ chân thế giới, độ lệch thế giới bàn / ngón (None = theo bàn),
/// phía gối chìa ra.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DichChan {
    pub co_chan: V3,
    pub d_ban: M3,
    pub d_ngon: Option<M3>,
    pub huong_goi: V3,
}

fn dat_mot_khung(k: &BoKhung, cd: &mut ChuyenDong, c: &Chan, f: usize, d: &DichChan) {
    let goc = the_gioi_d(k, cd, f)[c.i_u].w_axis.truncate(); // khớp háng sau khi hông đã xoay/dời
    let (co, hg) = (d.co_chan, d.huong_goi);
    let (d1, d2, _) = ik_hai_doan(goc, co, c.dai1, c.dai2, hg);
    let n = don_vi(don_vi(co - goc, Some(-LEN)).cross(hg), Some(TRAI));
    dat_delta(k, cd, f, c.i_u, he(d1, vuong(n, d1)) * c.he_u0.transpose());
    dat_delta(k, cd, f, c.i_l, he(d2, vuong(n, d2)) * c.he_v0.transpose());
    dat_delta(k, cd, f, c.i_f, d.d_ban);
    if let Some(i_t) = c.i_t {
        dat_delta(k, cd, f, i_t, d.d_ngon.unwrap_or(d.d_ban));
    }
}

/// Đặt chân bên `ben` ở RIÊNG khung `f` theo `d` (mỗi khung một phía gối được — dùng cho `bam_san`).
/// Thiếu xương → `ThieuXuong`; `f` ngoài clip / số không hữu hạn → `ThamSoSai`.
pub fn dat_chan_khung(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, f: usize, d: &DichChan) -> Result<(), LoiDong> {
    let c = chuan_bi(k, ben)?;
    if f >= cd.so_khung {
        return Err(LoiDong::ThamSoSai(format!("dat_chan_khung: khung {f} ngoài clip {} khung", cd.so_khung)));
    }
    let huu_han = d.co_chan.is_finite() && d.d_ban.is_finite() && d.huong_goi.is_finite();
    if !huu_han || d.d_ngon.is_some_and(|m| !m.is_finite()) {
        return Err(LoiDong::ThamSoSai("dat_chan_khung: đích có NaN/vô cực".into()));
    }
    if cd.so_xuong != k.so_xuong() || cd.xoay.len() < cd.so_khung * cd.so_xuong || cd.tinh_tien.len() < cd.so_khung * cd.so_xuong {
        return Err(LoiDong::ThamSoSai("dat_chan_khung: chuyển động khác số xương khung".into()));
    }
    dat_mot_khung(k, cd, &c, f, d);
    Ok(())
}

/// Như `dat_chan` nhưng chọn phía gối chìa ra `huong_goi` (tham số `huong_goi` của Python).
pub fn dat_chan_goi(
    k: &BoKhung,
    cd: &mut ChuyenDong,
    ben: Ben,
    co_chan: &[V3],
    d_ban: Option<&[M3]>,
    d_ngon: Option<&[M3]>,
    huong_goi: V3,
) -> Result<(), LoiDong> {
    let c = chuan_bi(k, ben)?;
    kiem_vao(cd, k, co_chan, d_ban, d_ngon)?;
    if !huong_goi.is_finite() {
        return Err(LoiDong::ThamSoSai("dat_chan: huong_goi có NaN/vô cực".into()));
    }
    for (f, &co) in co_chan.iter().enumerate() {
        let d_ban_f = d_ban.map_or(M3::IDENTITY, |d| d[f]);
        let d = DichChan { co_chan: co, d_ban: d_ban_f, d_ngon: d_ngon.map(|d| d[f]), huong_goi };
        dat_mot_khung(k, cd, &c, f, &d);
    }
    Ok(())
}
