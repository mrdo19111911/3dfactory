//! Dùng chung cho `uc_don_cd.rs` (chẩn đoán) và `uc_don_cong.rs` (bảng cổng): mức nhịp đòn ở vai 150°, tư thế theo mức,
//! đo ô `vai_150` L/R bằng đúng thước + ngưỡng P/N của cổng (k = 6, LBS), dòng in một ô.
#![allow(dead_code)]

use crate::chung_cong::lbs;
use xuong_do_da::cong::ban_kinh_vung::ti_le_co;
use xuong_do_da::cong::{chuan_bi_vung, do_mot_o, gan_tu_the, VungDo};
use xuong_do_da::kieu::{CapCong, ChiSo, VungKhop};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::vai_nhip::{don_xuong_dong_do, nang_nghi_do, phan_nhip_do, vai_nhip_muc_nv};
use xuong_do_da::tu_the_chuan::{tu_the, CachVai, TuTheChuan};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

/// Các mức nhịp đòn (tên, độ đòn so với nghỉ) ở tổng nâng 150°: 0 = tư thế cổng cũ; theo `xuong_don.rs`; 20/25/30;
/// 2:1 (`vai_nhip`). Mức tính theo E0 bên trái (gương: hai bên như nhau).
pub fn muc_nhip(k: &BoKhung) -> Vec<(String, f64)> {
    let e0 = nang_nghi_do(k, false).expect("khung có cánh tay");
    let xd = don_xuong_dong_do(150.0, e0);
    let hai_mot = phan_nhip_do(150.0) - phan_nhip_do(e0);
    vec![("0_cu".into(), 0.0), (format!("{xd:.1}_xuong_don"), xd), ("20".into(), 20.0), ("25".into(), 25.0),
         ("30".into(), 30.0), (format!("{hai_mot:.1}_2:1"), hai_mot)]
}

/// Tư thế `vai_150` ở mức đòn `don` (0 → đúng tư thế cổng CŨ `vai_150_cu`; từ đợt 13 lượt 2 cổng dùng mức `xuong_don.rs`).
pub fn tu_the_muc(nv: &NhanVat, don: f64) -> TuTheChuan {
    let mut t = if don == 0.0 {
        let mut c = tu_the(&nv.khung, "vai_150_cu", CachVai::KhongChiaDon).unwrap();
        c.ten = "vai_150".into();
        c
    } else {
        vai_nhip_muc_nv(nv, 150.0, don).unwrap()
    };
    t.tu_the.hinh = vec![0.0; nv.hinh.len()];
    t
}

/// Một ô vai đã đo.
pub struct OVai {
    pub phai: bool,
    pub vd: VungDo,
    pub cs: ChiSo,
    pub truot_p: Vec<String>,
    pub truot_n: Vec<String>,
}

/// Một tư thế đã gắn: (đỉnh, thế giới, ma trận da).
pub type Gan = (Vec<Vec3>, Vec<Mat4>, Vec<Mat4>);

/// Gắn tư thế `tt` cho `nv` (đã cắt k) rồi đo hai ô `vai_150` (L, R) như cổng.
pub fn do_vai(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], tt: &TuTheChuan) -> (Gan, [OVai; 2]) {
    let g = gan_tu_the(nv, lbs(nv).as_ref(), phu, tt).unwrap();
    let s = ti_le_co(&nv.dinh);
    let o = [false, true].map(|phai| {
        let i = nv.khung.vrm_xuong(if phai { TenVrm::RightUpperArm } else { TenVrm::LeftUpperArm }).unwrap();
        let vd = chuan_bi_vung(nv, &VungKhop::moi(i));
        let cs = do_mot_o(nv, &vd, &g.2, &g.1, &g.0);
        let vrm = if phai { "rightUpperArm" } else { "leftUpperArm" };
        let [truot_p, truot_n] = [CapCong::P, CapCong::N].map(|c| kiem(&cs, &nhan_mm(&nguong_o_voi(BoNen::V5, "vai_150", vrm, c), s)));
        OVai { phai, vd, cs, truot_p, truot_n }
    });
    (g, o)
}

/// Dòng `DO` của một ô (mọi chỉ số P + lật/xuyên; lồi/lõm in để tham khảo — thước tới tâm khớp đã dời).
pub fn dong(nhan: &str, o: &OVai) -> String {
    let c = &o.cs;
    format!("DO {nhan} {} | V {:.3} bep {} cmax {:.2} cmin {:.3} gian2 {} lat {} xuyen {} nep {} | loi {:.2} lom {:.2} | P {} {:?} | N(tk) {:?}",
            if o.phai { "R" } else { "L" }, c.v_v0, c.bep05, c.canh_max, c.canh_min, c.gian2, c.lat, c.xuyen_them, c.nep_moi,
            c.loi_mm, c.lom_mm, if o.truot_p.is_empty() { "DAT" } else { "TRUOT" }, o.truot_p, o.truot_n)
}
