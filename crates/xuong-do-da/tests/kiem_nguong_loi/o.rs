//! Một ô (tư thế × khớp gốc chi) của APP với mọi thước: cổng P/N hiện tại, P+(i), và các thước lệch pháp tuyến (snapshot, quay cứng, bao).
use super::ab::{la_soi, LOP_I};
use super::doi::*;
use super::phap::*;
use xuong_do_da::cong::{chuan_bi_vung_o, do_mot_o_voi, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::{la_tam_theo_cha, nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nguong_p_o, nhan_mm, BangP};
use xuong_kieu::kieu::*;

pub struct O<'a> {
    pub ca: &'a Ca,
    pub tu: &'a Tu,
    pub vrm: String,
    pub x: usize,
    pub vd: VungDo,
    pub cha: bool,
    pub than: Vec<u32>,
    pub nb: Vec<Vec3>,
    pub p0: Nguong,
    pub n0: Nguong,
    pub p1: Nguong,
    pub bp: Vec<String>,
    pub bn: Vec<String>,
    pub rigid: Vec<Vec3>,
    pub rigid_n: Vec<Vec3>,
    pub rigid_thr: (f32, u32),
    pub lo: Vec<f32>,
    pub hi: Vec<f32>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Bat {
    pub p: bool,
    pub n: bool,
    pub nll: bool,
    pub i: bool,
    pub snap: Do,
    pub rig: Do,
    pub env: (f32, u32),
    pub loi: f32,
    pub lom: f32,
}

pub fn thr_n(b: Do) -> (f32, u32) {
    (b.max_abs * 1.05 + 0.1, ((b.dem as f64 * 1.05 - 1e-6).ceil() as u32).max(b.dem + 1))
}

fn moi_ten(a: &[String], b: &[String]) -> bool {
    a.iter().any(|x| !b.contains(x))
}

impl<'a> O<'a> {
    /// `khac`: các tư thế cùng tên của ứng viên hợp lệ dùng dựng bao.
    pub fn moi(ca: &'a Ca, tt: &str, vrm: &str, khac: &[&Tu]) -> O<'a> {
        let tu = ca.tu(tt);
        let (_, v) = tu.o.iter().find(|(n, _)| n == vrm).expect("vùng");
        let s = ca.s;
        let (p1, p0) = {
            let mut n = nguong_p_o(BangP::Moi, tt, vrm);
            let p0 = nhan_mm(&n, s);
            if let (true, Some(&(_, l, m))) = (la_soi(tt, vrm), LOP_I.iter().find(|x| x.0 == tt)) {
                (n.loi_max_mm, n.lom_min_mm) = (Some(l), Some(m));
            }
            (nhan_mm(&n, s), p0)
        };
        let n0 = nhan_mm(&nguong_o_voi(BoNen::V6, tt, vrm, CapCong::N), s);
        let (than, nb) = (tap_than(&ca.nvk, v.xuong, s), n_dinh(&tu.dinh, &ca.nvk.tam));
        let rigid = cung_theo_than(&ca.nvk, &tu.m, xuong_than(&ca.nvk, v.xuong));
        let rigid_n = n_dinh(&rigid, &ca.nvk.tam);
        let rigid_thr = thr_n(do_lech(&than, &tu.dinh, &rigid, &rigid_n, s));
        let cac: Vec<&[Vec3]> = khac.iter().map(|t| &t.dinh[..]).collect();
        let (lo, hi) = bao(&than, &cac, &tu.dinh, &nb, s);
        let vd = chuan_bi_vung_o(&ca.nvk, v, tt);
        let cha = la_tam_theo_cha(tt, vrm);
        let cs = do_mot_o_voi(&ca.nvk, &vd, &tu.m, &tu.tg, &tu.dinh, cha);
        O { ca, tu, vrm: vrm.into(), x: v.xuong, vd, cha, than, nb, bp: kiem(&cs, &p0), bn: kiem(&cs, &n0), p0, n0, p1, rigid, rigid_n, rigid_thr, lo, hi }
    }

    pub fn thu(&self, moi: &[Vec3]) -> Bat {
        let cs = do_mot_o_voi(&self.ca.nvk, &self.vd, &self.tu.m, &self.tu.tg, moi, self.cha);
        let kn = kiem(&cs, &self.n0);
        let s = self.ca.s;
        Bat {
            p: moi_ten(&kiem(&cs, &self.p0), &self.bp),
            n: moi_ten(&kn, &self.bn),
            nll: kn.iter().any(|x| x == "loi" || x == "lom") && moi_ten(&kn, &self.bn),
            i: moi_ten(&kiem(&cs, &self.p1), &[]) && kiem(&cs, &self.p1).iter().any(|x| x == "loi" || x == "lom"),
            snap: do_lech(&self.than, moi, &self.tu.dinh, &self.nb, s),
            rig: do_lech(&self.than, moi, &self.rigid, &self.rigid_n, s),
            env: ngoai_bao(&self.than, moi, &self.tu.dinh, &self.nb, s, &self.lo, &self.hi),
            loi: cs.loi_mm,
            lom: cs.lom_mm,
        }
    }
}
