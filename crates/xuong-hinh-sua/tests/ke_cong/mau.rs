//! Ngoài mẫu của nguồn kẽ: biến thể của tư thế `nam_tay` của cổng (nhân góc mọi ghi xoay: 4 ngón dài × f_ngon, chuỗi
//! LỆCH × f_cai — chuỗi lệch nhận theo cấu trúc như `ke/vung.rs`), đo 30 ô nắm tay bằng thước ô của cổng (`do_mot_o`,
//! ngưỡng P bảng A của `nam_tay`), so TẮT (LBS) với BẬT.
use crate::so;
use xuong_do_da::cong::{ban_kinh_vung::ti_le_co, chuan_bi_vung, do_mot_o, gan_tu_the};
use xuong_do_da::kieu::{CapCong, ChiSo};
use xuong_do_da::nen_o::{nguong_o_voi, BoNen};
use xuong_do_da::nguong::{kiem, nhan_mm};
use xuong_do_da::tu_the_chuan::TuTheChuan;
use xuong_kieu::kieu::*;

/// Mặt nạ xương thuộc chuỗi lệch (đốt 1 lệch ≥ `goc_lech` với đốt 1 kề).
fn xuong_lech(k: &BoKhung, goc_lech: f64) -> Vec<bool> {
    let (chu, goc) = xuong_phu::ngon_cai::ro::ma_chuoi(k);
    let lech: Vec<bool> = (0..goc.len()).map(|i| xuong_phu::ngon_cai::ro::goc_ke(k, &goc, i) >= goc_lech).collect();
    chu.iter().map(|c| c.is_some_and(|c| lech[c])).collect()
}

/// Tư thế `g` với góc mỗi ghi nhân f_ngon (chuỗi thường) / f_cai (chuỗi lệch), như `xuong-do-da/tests/nam_tay_cd/pose.rs`.
pub fn bien_the(k: &BoKhung, g: &TuTheChuan, f_ngon: f64, f_cai: f64) -> TuTheChuan {
    let (nghi, lech) = (nghi_cuc_bo(k), xuong_lech(k, 0.3));
    let mut t = g.clone();
    for gh in &g.ghi {
        let f = if lech[gh.xuong] { f_cai } else { f_ngon };
        let r0 = DQuat::from_mat3(&DMat3::from_mat4(k.xuong[gh.xuong].nghi.as_dmat4())).normalize();
        let q = DQuat::from_axis_angle(r0.inverse() * gh.truc.as_dvec3(), gh.goc as f64 * f).normalize();
        let qf = Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32);
        t.xoay[gh.xuong] = qf;
        t.tu_the.cuc_bo[gh.xuong] = Trs { r: (nghi[gh.xuong].r * qf).normalize(), ..nghi[gh.xuong].clone() };
    }
    t
}

/// Đo mọi ô của `t` với bộ gắn `g`: (tên ô, chỉ số, đạt P).
fn do_dang(nv: &NhanVat, g: &dyn GanDa, t: &TuTheChuan) -> Vec<(String, ChiSo, bool)> {
    let (x, tg, m) = gan_tu_the(nv, g, &xuong_phu::chuoi::mac_dinh(), t).expect("đặt tư thế");
    let s = ti_le_co(&nv.dinh);
    t.vung.iter().map(|v| {
        let vrm = nv.khung.vrm_cua(v.xuong).map(|t| t.ten()).unwrap_or("");
        let ng = nhan_mm(&nguong_o_voi(BoNen::V6, "nam_tay", vrm, CapCong::P), s);
        let c = do_mot_o(nv, &chuan_bi_vung(nv, v), &m, &tg, &x);
        let dat = kiem(&c, &ng).is_empty();
        (nv.khung.xuong[v.xuong].ten.clone(), c, dat)
    }).collect()
}

/// Kết quả một dáng: (tên, số ô, đạt tắt, đạt bật, dòng tệ > 5 %, ô đạt→trượt).
pub struct KetQua {
    pub ten: String,
    pub so_o: usize,
    pub dat_tat: usize,
    pub dat_bat: usize,
    pub te: Vec<String>,
    pub mat: Vec<String>,
}

/// Đo các dáng ngoài mẫu (nắm nửa chừng 0,33 / 0,67; chỉ chuỗi lệch; chỉ 4 ngón) với `tat` / `bat`.
pub fn ngoai_mau(nv: &NhanVat, t_nam: &TuTheChuan, tat: &dyn GanDa, bat: &dyn GanDa) -> Vec<KetQua> {
    let dang: [(&str, f64, f64); 4] = [("nắm 0,33", 0.33, 0.33), ("nắm 0,67", 0.67, 0.67), ("chỉ cái (dạng riêng)", 0.0, 1.0),
                                       ("chỉ 4 ngón", 1.0, 0.0)];
    dang.iter().map(|&(ten, fn_, fc)| {
        let t = bien_the(&nv.khung, t_nam, fn_, fc);
        let (a, b) = (do_dang(nv, tat, &t), do_dang(nv, bat, &t));
        let mut kq = KetQua { ten: ten.into(), so_o: a.len(), dat_tat: 0, dat_bat: 0, te: Vec::new(), mat: Vec::new() };
        for ((o, x, dx), (_, y, dy)) in a.iter().zip(&b) {
            kq.dat_tat += usize::from(*dx);
            kq.dat_bat += usize::from(*dy);
            if *dx && !*dy {
                kq.mat.push(o.clone());
            }
            kq.te.extend(so::te_hon(o, x, y));
            if so::te_hon(o, x, y).len() + usize::from(*dx != *dy) > 0 {
                println!("    {ten} {o}: tắt {} → bật {}", so::dong(x), so::dong(y));
            }
        }
        kq
    }).collect()
}
