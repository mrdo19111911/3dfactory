//! Chạy CỔNG P (`chay_cong_k`, cấu hình mặc định k = 6) cho một cấu hình da, rồi đo lại từng ô bằng ĐÚNG thước cổng
//! (`do_mot_o_voi`, cùng tư thế, cùng tâm theo cha) — kiểm trùng từng ô với kết quả cổng — kèm số đo mức B (`do_them`).
use super::do_them::{do_b, phap_dinh, ThemB, TuTheDo};
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, do_mot_o_voi, gan_tu_the, CauHinhCong, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::nen_o::la_tam_theo_cha;
use xuong_do_da::nguong::{nguong_p_o, nhan_mm, BangP};
use xuong_do_da::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

pub type TaoGan<'a> = &'a dyn Fn(&NhanVat) -> Box<dyn GanDa>;

#[derive(Clone, Debug)]
pub struct ODo {
    pub tu_the: String,
    pub vrm: String,
    pub cs: ChiSo,
    /// Ngưỡng P bảng CŨ (trước 2026-12-12, `BangP::Cu`; đã nhân tỉ lệ cỡ người) — mô phỏng mức A/B áp lên bảng này.
    pub ng: Nguong,
    pub b: ThemB,
}

pub struct KetQua {
    pub ma: String,
    pub o: Vec<ODo>,
    pub s: f32,
    pub cong: KetQuaCong,
}

/// Bối cảnh một nhân vật đã cắt k + bộ gắn + 17 tư thế (dùng lại cho phá thử).
pub struct BoiCanh<'a> {
    pub nvk: NhanVat,
    pub gan: Box<dyn GanDa>,
    pub phu: &'a [Box<dyn XuongPhu>],
    pub bo: Vec<TuTheChuan>,
    pub n0: Vec<Vec3>,
    pub s: f32,
}

impl<'a> BoiCanh<'a> {
    pub fn moi(nv: &NhanVat, tao: TaoGan, phu: &'a [Box<dyn XuongPhu>]) -> Self {
        let nvk = cat_nhan_vat(nv, CauHinhCong::default().k);
        let gan = tao(&nvk);
        let bo = bo_17(&nvk).expect("17 tư thế");
        let n0 = phap_dinh(&nvk.dinh, &nvk.tam);
        let s = ti_le_co(&nvk.dinh);
        BoiCanh { nvk, gan, phu, bo, n0, s }
    }

    /// (da tư thế, ma trận thế giới, ma trận da) của tư thế `ten`.
    pub fn tu_the(&self, ten: &str) -> (&TuTheChuan, Vec<Vec3>, Vec<Mat4>, Vec<Mat4>) {
        let t = self.bo.iter().find(|t| t.ten == ten).expect("tư thế");
        let (d, tg, m) = gan_tu_the(&self.nvk, self.gan.as_ref(), self.phu, t).expect("gắn");
        (t, d, tg, m)
    }

    pub fn vrm(&self, x: usize) -> String {
        self.nvk.khung.vrm_cua(x).map(|t| t.ten().to_string()).unwrap_or_default()
    }

    /// Vùng đo của ô (tư thế `t`, VRM `vrm`).
    pub fn vung(&self, t: &TuTheChuan, vrm: &str) -> VungDo {
        let v = t.vung.iter().find(|v| self.vrm(v.xuong) == vrm).expect("vùng");
        chuan_bi_vung(&self.nvk, v)
    }

    /// Đo một ô (thước cổng + mức B) trên lưới `moi` bất kỳ (lưới phá thử).
    pub fn do_o(&self, ten: &str, vd: &VungDo, moi: Vec<Vec3>, tg: &[Mat4], mtd: &[Mat4]) -> (ChiSo, ThemB) {
        let vrm = self.vrm(vd.vung.xuong);
        let cs = do_mot_o_voi(&self.nvk, vd, mtd, tg, &moi, la_tam_theo_cha(ten, &vrm));
        let c1 = tg[vd.vung.xuong].w_axis.truncate();
        let td = TuTheDo::moi(&self.nvk, mtd, moi, &self.n0, self.s);
        let b = do_b(&self.nvk, vd, &td, mtd, c1);
        (cs, b)
    }
}

pub fn chay(ma: &str, nv: &NhanVat, tao: TaoGan, phu: &[Box<dyn XuongPhu>]) -> KetQua {
    let t0 = std::time::Instant::now();
    let cong = chay_cong_k(nv, tao, phu, CapCong::P, &CauHinhCong::default());
    let bc = BoiCanh::moi(nv, tao, phu);
    let mut o = Vec::new();
    for t in &bc.bo {
        let (d, tg, m) = gan_tu_the(&bc.nvk, bc.gan.as_ref(), phu, t).expect("gắn");
        let td = TuTheDo::moi(&bc.nvk, &m, d, &bc.n0, bc.s);
        for v in &t.vung {
            let vrm = bc.vrm(v.xuong);
            let vd = chuan_bi_vung(&bc.nvk, v);
            let cs = do_mot_o_voi(&bc.nvk, &vd, &m, &tg, &td.moi, la_tam_theo_cha(&t.ten, &vrm));
            let g = &cong.o[o.len()];
            assert_eq!(g.chi_so, cs, "{ma} {} {vrm}: thước lại ≠ cổng", t.ten);
            let c1 = tg[v.xuong].w_axis.truncate();
            let b = do_b(&bc.nvk, &vd, &td, &m, c1);
            let ng = nhan_mm(&nguong_p_o(BangP::Cu, &t.ten, &vrm), bc.s);
            o.push(ODo { tu_the: t.ten.clone(), vrm, cs, ng, b });
        }
    }
    assert_eq!(o.len(), cong.o.len());
    println!("DO {ma}: cổng P {}/67 ({:.0} s)", cong.o.iter().filter(|x| x.truot.is_empty()).count(), t0.elapsed().as_secs_f64());
    KetQua { ma: ma.into(), o, s: bc.s, cong }
}
