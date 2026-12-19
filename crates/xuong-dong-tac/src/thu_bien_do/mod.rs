//! Thử biên độ khớp — port `bo_xuong/_dong_thu.py` BẢN MỚI NHẤT. Các đoạn chạy lần lượt, nghỉ xen giữa;
//! meta `doan` (danh sách `DoanThu` dạng JSON) và `goc_do` (góc đoạn đang chạy theo khung, độ).

pub mod ban_le;
pub mod ngon;
pub mod than_dau;
pub mod vai;

use std::f64::consts::PI;

use crate::kieu::{
    can, co_ngon, BoKhung, BoSinhDongTac, ChuyenDong, DoanThu, DongTacRa, HamDoan, LoiDong, MoTaThamSo, TenVrm, ThamSo,
    ThuBienDo,
};

/// Giây cho đoạn một chiều, hai chiều, và nghỉ xen giữa.
pub const GIAY_MOT_CHIEU: f64 = 2.0;
pub const GIAY_HAI_CHIEU: f64 = 3.0;
pub const GIAY_NGHI: f64 = 0.3;

const THAM_SO: &[MoTaThamSo] = &[];

/// Xương bắt buộc (như `CAN` Python).
pub const CAN: &[TenVrm] = {
    use TenVrm::*;
    &[Spine, Chest, Head, LeftUpperArm, LeftLowerArm, LeftHand, LeftUpperLeg, LeftLowerLeg, LeftFoot,
      RightUpperArm, RightLowerArm, RightHand, RightUpperLeg, RightLowerLeg, RightFoot]
};

impl BoSinhDongTac for ThuBienDo {
    fn ten(&self) -> &'static str {
        "thu_bien_do"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO)?;
        thu_bien_do(khung, ts.fps)
    }
}

/// (tên đoạn, khớp, góc tối đa độ, hai chiều ±?, hàm đặt) — thứ tự như `DOAN` Python.
pub fn ds_doan() -> Vec<(&'static str, TenVrm, f64, bool, HamDoan)> {
    use TenVrm::*;
    vec![
        ("gap_khuyu", LeftLowerArm, 140.0, false, ban_le::khuyu as HamDoan),
        ("van_cang_tay", LeftHand, 90.0, true, ban_le::van_cang_tay),
        ("gio_tay", LeftUpperArm, 150.0, false, vai::gio_tay),
        ("gap_goi", LeftLowerLeg, 130.0, false, ban_le::goi),
        ("gap_hang", LeftUpperLeg, 100.0, false, vai::hang),
        ("cui_ngua_dau", Head, 40.0, true, than_dau::dau),
        ("van_than", Spine, 40.0, true, than_dau::than),
    ]
}

/// Tiến độ của một đoạn `n` khung: hai chiều sin(2πs), một chiều 0,5 − 0,5·cos(2πs); khung cuối = 0.
pub fn tien_do(n: usize, hai: bool) -> Vec<f64> {
    let mut p: Vec<f64> = (0..n)
        .map(|i| {
            let s = i as f64 / (n - 1) as f64;
            if hai { (2.0 * PI * s).sin() } else { 0.5 - 0.5 * (2.0 * PI * s).cos() }
        })
        .collect();
    if let Some(x) = p.last_mut() {
        *x = 0.0;
    }
    p
}

/// Sinh cả bài thử (7 đoạn + nắm tay nếu có ngón), nghỉ xen giữa. Meta `doan`, `goc_do` (JSON) như Python;
/// `moc` = (tên đoạn, giây bắt đầu).
pub fn thu_bien_do(k: &BoKhung, fps: f64) -> Result<DongTacRa, LoiDong> {
    can(k, CAN, "thu_bien_do")?;
    if !(fps.is_finite() && fps > 0.0 && fps <= 10_000.0) {
        return Err(LoiDong::ThamSoSai(format!("thu_bien_do: fps {fps} phải trong (0, 10000]")));
    }
    let mut ds = ds_doan();
    if co_ngon(k) {
        ds.push(("nam_tay", TenVrm::LeftIndexProximal, 80.0, false, ngon::nam as HamDoan));
    }
    let nghi = ((GIAY_NGHI * fps).round_ties_even() as usize).max(2);
    let so: Vec<usize> = ds
        .iter()
        .map(|d| (((if d.3 { GIAY_HAI_CHIEU } else { GIAY_MOT_CHIEU }) * fps).round_ties_even() as usize).max(5))
        .collect();
    let tong = nghi + so.iter().map(|n| n + nghi).sum::<usize>();
    let mut cd = ChuyenDong::nghi(k, tong, fps as f32, "thu_bien_do");
    let (mut goc_do, mut doan, mut moc, mut dau) = (vec![0.0; tong], Vec::new(), Vec::new(), nghi);
    for ((ten, khop, goc_max, hai, ham), &n) in ds.into_iter().zip(&so) {
        let g = ham(k, &mut cd, dau..dau + n, &tien_do(n, hai))?;
        goc_do[dau..dau + n].copy_from_slice(&g);
        doan.push(DoanThu { ten, khung_dau: dau, khung_cuoi: dau + n - 1, khop, goc_max });
        moc.push((ten.to_string(), dau as f64 / fps));
        dau += n + nghi;
    }
    ghi_meta(&mut cd, &doan, &goc_do);
    Ok(DongTacRa { cd, cham: Vec::new(), moc })
}

fn ghi_meta(cd: &mut ChuyenDong, doan: &[DoanThu], goc_do: &[f64]) {
    let d: Vec<String> = doan
        .iter()
        .map(|d| format!("[\"{}\", {}, {}, \"{}\", {:?}]", d.ten, d.khung_dau, d.khung_cuoi, d.khop.ten(), d.goc_max))
        .collect();
    let g: Vec<String> = goc_do.iter().map(|x| format!("{:?}", (x * 1e4).round() / 1e4)).collect();
    cd.meta.insert("dong_tac".into(), "\"thu_bien_do\"".into());
    cd.meta.insert("doan".into(), format!("[{}]", d.join(", ")));
    cd.meta.insert("goc_do".into(), format!("[{}]", g.join(", ")));
    cd.meta.insert(
        "ghi_chu".into(),
        "\"doan = [tên, khung đầu, khung cuối (tính cả), khớp (tên VRM; làm đối xứng cả hai bên), góc tối đa (độ)]; \
         goc_do = góc của đoạn đang chạy theo từng khung\""
            .into(),
    );
}
