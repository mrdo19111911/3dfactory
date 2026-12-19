//! Đặt chân NHANH, trùng từng bit `dat_chan` / `dat_chan_khung` (xuong-dong-ik) + đo góc khớp bằng `goc_khop`.
//!
//! Bản gốc mỗi lần đặt một khung dựng lại cả FK khung xương (`the_gioi_d`) chỉ để lấy vị trí khớp háng, và dựng
//! lại số đo chân. Ở đây: háng tính một lần cho mỗi khung bằng FK riêng chuỗi tổ tiên (cùng phép tính, cùng thứ
//! tự → cùng bit), số đo chân + trục đo khớp dựng một lần, quaternion f64 giữ đồng bộ với `cd` (đã qua f32).
//! Háng chỉ phụ thuộc tổ tiên của đùi nên đứng yên khi chỉ đổi xương chân. Chỉ dùng khi đầu vào hữu hạn và chân
//! không suy biến; không thì rơi về hàm gốc (báo đúng lỗi cũ). Đường gốc giữ lại cho test (`bien_chan::tests::CHAM`).

use xuong_dong::gioi_han::ban_le::{cong_bu, truc_do};
use xuong_dong::gioi_han::{goc_the_gioi, TrucDo, TuyChonDo};
use xuong_dong::huong::{dau_nghi, don_vi, huong, q_sang_d, q_sang_f, sang_d, xoay_nghi, LEN, TRAI};
use xuong_dong::kieu::{M4, Q};
use xuong_dong::xoay_tg::{q_dat_delta_thuan, KhungD};
use xuong_dong_ik::hai_doan::ik_hai_doan;

use crate::kieu::{dat_chan, BanChan, Ben, BoKhung, ChuyenDong, DichChan, GioiHanKhop, LoiDong, TenVrm, M3, TRUOC, V3};
use xuong_dong::tra_xuong::theo_ben;

/// Đường chậm (gốc) bật trong test để so trùng bit.
pub(crate) fn duong_cham() -> bool {
    #[cfg(test)]
    {
        super::kiem_trung_bit::CHAM.with(|c| c.get())
    }
    #[cfg(not(test))]
    {
        false
    }
}

pub(crate) struct DatNhanh {
    i: [usize; 3],
    i_t: Option<usize>,
    dai: (f64, f64),
    he_nghi: (M3, M3),
    hong: Vec<V3>,
    /// Nghỉ trực chuẩn (như `xoay_nghi`) + quaternion f64 mọi xương từng khung.
    kd: KhungD,
    xoay: Vec<Vec<Q>>,
    /// Với từng khớp đo: (R0, trục đo).
    do_goc: Vec<(M3, TrucDo)>,
}

fn he(u: V3, n: V3) -> M3 {
    M3::from_cols(u, n, u.cross(n))
}

fn vuong(n: V3, u: V3) -> V3 {
    don_vi(n - n.dot(u) * u, None)
}

/// Vị trí xương `b` ở khung `f` = cột tịnh tiến của `the_gioi_d(k, cd, f)[b]`, chỉ FK chuỗi tổ tiên.
fn vi_tri(kd0: &KhungD, cd: &ChuyenDong, f: usize, b: usize) -> V3 {
    let mut chuoi = vec![b];
    while let Some(a) = kd0.cha[*chuoi.last().unwrap()] {
        chuoi.push(a);
    }
    let mut w: Option<M4> = None;
    for &x in chuoi.iter().rev() {
        let l0 = match kd0.cha[x] {
            Some(c) => kd0.nghi[c].inverse() * kd0.nghi[x],
            None => kd0.nghi[x],
        };
        let o = cd.o(f, x);
        let r = M3::from_mat4(l0) * M3::from_quat(q_sang_d(cd.xoay[o]).normalize());
        let t = l0.w_axis.truncate() + sang_d(cd.tinh_tien[o]);
        let l = M4::from_cols(r.x_axis.extend(0.0), r.y_axis.extend(0.0), r.z_axis.extend(0.0), t.extend(1.0));
        w = Some(match w {
            Some(p) => p * l,
            None => l,
        });
    }
    w.map_or(V3::ZERO, |m| m.w_axis.truncate())
}

impl DatNhanh {
    /// None (thiếu xương / chân suy biến / khớp không hợp lệ) → dùng hàm gốc để báo đúng lỗi cũ.
    pub(crate) fn moi(k: &BoKhung, cd: &ChuyenDong, ben: Ben, khop: &[(usize, GioiHanKhop)]) -> Option<Self> {
        if duong_cham() || cd.so_xuong != k.so_xuong() {
            return None;
        }
        let [u, l, f] = [TenVrm::LeftUpperLeg, TenVrm::LeftLowerLeg, TenVrm::LeftFoot].map(|t| k.vrm_xuong(theo_ben(ben, t)));
        let (i_u, i_l, i_f) = (u?, l?, f?);
        let i_t = k.vrm_xuong(theo_ben(ben, TenVrm::LeftToes));
        let (hong0, goi0, co0) = (dau_nghi(k, i_u), dau_nghi(k, i_l), dau_nghi(k, i_f));
        let (dai1, dai2) = ((goi0 - hong0).length(), (co0 - goi0).length());
        if !(dai1 > 1e-9 && dai2 > 1e-9 && (hong0 - co0).cross(TRUOC).length() > 1e-9) {
            return None;
        }
        let n0 = don_vi(huong(hong0, co0).cross(TRUOC), None);
        let (u0, v0) = (huong(hong0, goi0), huong(goi0, co0));
        let kd0 = KhungD::tu_khung(k);
        let hong = (0..cd.so_khung).map(|f| vi_tri(&kd0, cd, f, i_u)).collect();
        let xoay = (0..cd.so_khung).map(|f| (0..cd.so_xuong).map(|b| q_sang_d(cd.xoay[cd.o(f, b)])).collect()).collect();
        let do_goc = khop.iter().map(|(i, gh)| (xoay_nghi(k, *i), truc_do(k, *i, gh.ten, TuyChonDo::default()))).collect();
        Some(Self {
            i: [i_u, i_l, i_f],
            i_t,
            dai: (dai1, dai2),
            he_nghi: (he(u0, vuong(n0, u0)), he(v0, vuong(n0, v0))),
            hong,
            kd: kd0.truc_chuan(),
            xoay,
            do_goc,
        })
    }

    /// Như `dat_delta` (ghi f32 vào `cd`), giữ bản f64 đồng bộ.
    fn dat_xuong(&mut self, cd: &mut ChuyenDong, f: usize, b: usize, d: M3) {
        let q = q_sang_f(q_dat_delta_thuan(&self.kd, &self.xoay[f], b, d));
        let o = cd.o(f, b);
        cd.xoay[o] = q;
        self.xoay[f][b] = q_sang_d(q);
    }

    /// Như `dat_chan_khung` (gối chìa về `TRUOC`): `d` hữu hạn do người gọi bảo đảm.
    pub(crate) fn dat(&mut self, cd: &mut ChuyenDong, f: usize, d: &DichChan) {
        let (co, hg) = (d.co_chan, d.huong_goi);
        let (d1, d2, _) = ik_hai_doan(self.hong[f], co, self.dai.0, self.dai.1, hg);
        let n = don_vi(don_vi(co - self.hong[f], Some(-LEN)).cross(hg), Some(TRAI));
        self.dat_xuong(cd, f, self.i[0], he(d1, vuong(n, d1)) * self.he_nghi.0.transpose());
        self.dat_xuong(cd, f, self.i[1], he(d2, vuong(n, d2)) * self.he_nghi.1.transpose());
        self.dat_xuong(cd, f, self.i[2], d.d_ban);
        if let Some(i_t) = self.i_t {
            self.dat_xuong(cd, f, i_t, d.d_ngon.unwrap_or(d.d_ban));
        }
    }

    /// Như `goc_khop` cho khớp thứ `j` (xương `i`) ở khung `f`.
    pub(crate) fn goc(&self, j: usize, i: usize, f: usize) -> [f64; 3] {
        let (r0, td) = &self.do_goc[j];
        let q = self.xoay[f][i];
        let v = *r0 * V3::new(q.x, q.y, q.z);
        let w = Q::from_xyzw(v.x, v.y, v.z, q.w).normalize();
        cong_bu(goc_the_gioi(w, &td.truc), td)
    }
}

/// Như `dat_chan(k, cd, ben, &d.co_chan, Some(&d.d_ban), Some(&d.d_ngon))` (gối về `TRUOC`), nhanh khi đầu vào sạch.
pub(crate) fn dat_chan_nhanh(k: &BoKhung, cd: &mut ChuyenDong, ben: Ben, d: &BanChan) -> Result<(), LoiDong> {
    let sach = d.co_chan.len() == cd.so_khung
        && d.d_ban.len() == cd.so_khung
        && d.d_ngon.len() == cd.so_khung
        && d.co_chan.iter().all(|p| p.is_finite())
        && d.d_ban.iter().chain(&d.d_ngon).all(|m| m.is_finite());
    match sach.then(|| DatNhanh::moi(k, cd, ben, &[])).flatten() {
        Some(mut n) => {
            for f in 0..cd.so_khung {
                n.dat(cd, f, &DichChan { co_chan: d.co_chan[f], d_ban: d.d_ban[f], d_ngon: Some(d.d_ngon[f]), huong_goi: TRUOC });
            }
            Ok(())
        }
        None => dat_chan(k, cd, ben, &d.co_chan, Some(&d.d_ban), Some(&d.d_ngon)),
    }
}
