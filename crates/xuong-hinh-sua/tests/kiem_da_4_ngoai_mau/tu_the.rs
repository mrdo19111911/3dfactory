//! Dựng tư thế NGOÀI tập mẫu bằng cùng phép xoay với `xuong-do-da::tu_the_chuan` (bản lề qua `gap_ban_le`; vai, háng,
//! cổ, cổ chân chép lại công thức vì bộ dựng gốc là private). Nhiều phần ghép được thành tư thế phối hợp.
use xuong_do_da::kieu::VungKhop;
use xuong_do_da::tu_the_chuan::{gap_ban_le, TuTheChuan};
use xuong_kieu::kieu::*;
use TenVrm as V;

#[derive(Clone, Copy)]
pub enum Phan {
    /// Khuỷu (cẳng tay) tới góc tuyệt đối, cả hai bên.
    Khuyu(f32),
    Goi(f32),
    Vai(f64),
    Hang(f64),
    /// Cổ ngửa tổng `g` độ (dương = ngửa), chia đều cổ/đầu.
    CoNgua(f64),
    CoChan(f64),
}

fn ben(t: V, phai: bool) -> V {
    if phai { t.doi_ben() } else { t }
}

struct B<'a> {
    k: &'a BoKhung,
    xoay: Vec<Quat>,
    vung: Vec<VungKhop>,
}

impl B<'_> {
    fn x(&self, t: V) -> usize {
        self.k.vrm_xuong(t).expect("khung thiếu xương VRM")
    }
    fn dau(&self, t: V) -> DVec3 {
        self.k.dau(self.x(t)).as_dvec3()
    }
    fn xoay(&mut self, b: usize, truc: DVec3, goc: f64) {
        let a = truc.normalize();
        let r0 = DQuat::from_mat3(&DMat3::from_mat4(self.k.xuong[b].nghi.as_dmat4())).normalize();
        let q = (DQuat::from_axis_angle(r0.inverse() * a, goc) * self.xoay[b].as_dquat()).normalize();
        self.xoay[b] = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
    }
    fn vung(&mut self, t: V) {
        let b = self.x(t);
        self.vung.push(VungKhop::moi(b));
    }
    fn ban_le(&mut self, t: V, g: f32) {
        let p = gap_ban_le(self.k, t, g).expect("bản lề");
        for (i, q) in p.xoay.iter().enumerate().filter(|(_, q)| **q != Quat::IDENTITY) {
            self.xoay[i] = *q;
        }
        self.vung.extend(p.vung);
    }
    fn phan(&mut self, p: Phan, phai: bool) {
        match p {
            Phan::Khuyu(g) => self.ban_le(ben(V::LeftLowerArm, phai), g),
            Phan::Goi(g) => self.ban_le(ben(V::LeftLowerLeg, phai), g),
            Phan::Vai(g) => {
                let (ct, cg) = (ben(V::LeftUpperArm, phai), ben(V::LeftLowerArm, phai));
                let d = (self.dau(cg) - self.dau(ct)).normalize();
                let truc = d.cross(DVec3::Y);
                let truc = if truc.length() > 1e-9 { truc } else { DVec3::Z * d.x.signum() };
                let them = g.to_radians() - d.angle_between(-DVec3::Y);
                let b = self.x(ct);
                self.xoay(b, truc, them);
                self.vung(ct);
            }
            Phan::Hang(g) => {
                let (dui, cang) = (ben(V::LeftUpperLeg, phai), ben(V::LeftLowerLeg, phai));
                let d = (self.dau(cang) - self.dau(dui)).normalize();
                let b = self.x(dui);
                self.xoay(b, d.cross(DVec3::Z), g.to_radians());
                self.vung(dui);
            }
            Phan::CoNgua(g) if !phai => {
                for t in [V::Neck, V::Head] {
                    let b = self.x(t);
                    self.xoay(b, DVec3::X, -g.to_radians() / 2.0);
                    self.vung(t);
                }
            }
            Phan::CoChan(g) => {
                let (cang, ban, ngon) = (ben(V::LeftLowerLeg, phai), ben(V::LeftFoot, phai), ben(V::LeftToes, phai));
                let (u, w) = (self.dau(ban) - self.dau(cang), self.dau(ngon) - self.dau(ban));
                let b = self.x(ban);
                self.xoay(b, u.cross(w), (-g).to_radians());
                self.vung(ban);
            }
            Phan::CoNgua(_) => {}
        }
    }
}

/// Ghép các phần (mỗi phần cả hai bên, cổ một lần) thành một tư thế. Mỗi xương chỉ nằm trong một phần.
pub fn dung(nv: &NhanVat, ten: &str, ps: &[Phan]) -> TuTheChuan {
    let k = &nv.khung;
    let mut b = B { k, xoay: vec![Quat::IDENTITY; k.so_xuong()], vung: Vec::new() };
    for &p in ps {
        b.phan(p, false);
        b.phan(p, true);
    }
    let cuc_bo = nghi_cuc_bo(k).into_iter().zip(&b.xoay).map(|(g, q)| Trs { r: (g.r * *q).normalize(), ..g }).collect();
    TuTheChuan {
        ten: ten.into(),
        tu_the: TuThe { cuc_bo, hinh: vec![0.0; nv.hinh.len()] },
        xoay: b.xoay,
        ghi: Vec::new(),
        vung: b.vung,
        doi_xung: false,
    }
}
