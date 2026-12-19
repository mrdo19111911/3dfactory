//! Thở: cột sống/ngực ngả nhẹ ra sau theo nhịp hít (hít nhanh hơn thở), đầu giữ hướng nhìn. Port `dong_tac.tho`.

use std::f64::consts::PI;

use crate::kieu::{
    can, dau_ben, q_truc, theo_ben, tuy, xoay_the_gioi, Ben, BoKhung, BoSinhDongTac, ChuyenDong, DongTacRa, LoiDong,
    MoTaThamSo, TenVrm, ThamSo, Tho, TRAI, TRUOC,
};

const THAM_SO: &[MoTaThamSo] = &[MoTaThamSo { ten: "chu_ky", nho: 2.0, lon: 8.0, mac_dinh: 4.0, don_vi: "s" }];
const CAN: &[TenVrm] = &[TenVrm::Spine, TenVrm::Chest];

impl BoSinhDongTac for Tho {
    fn ten(&self) -> &'static str {
        "tho"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO)?;
        tho(khung, ts.lay(&THAM_SO[0]), ts.fps)
    }
}

/// Biên độ ngực nở và vai nhô (rad) lúc hít đầy.
pub const NGUC_NO: f64 = 1.6 * PI / 180.0;
pub const VAI_NHO: f64 = 2.5 * PI / 180.0;

/// Mức hít ∈ [0, 1] ở pha `t` (0 = thở ra hết, 1 = hít đầy; hít nhanh hơn thở).
pub fn muc_hit(t: f64) -> f64 {
    0.5 - 0.5 * (2.0 * PI * (t + 0.07 * (2.0 * PI * t).sin())).cos()
}

/// Một chu kỳ thở `chu_ky` giây, lặp kín: spine/chest/upperChest ngả ra sau (0,3 / 1 / 0,5 × NGUC_NO), cổ + đầu bù
/// lại để mắt nhìn thẳng, xương đòn nhô VAI_NHO và cánh tay bù −0,8 phần đó. Tham số sai → `ThamSoSai`.
pub fn tho(k: &BoKhung, chu_ky: f64, fps: f64) -> Result<DongTacRa, LoiDong> {
    can(k, CAN, "tho")?;
    if !(chu_ky.is_finite() && chu_ky > 0.0 && fps.is_finite() && fps > 0.0) || chu_ky * fps > 1e6 {
        return Err(LoiDong::ThamSoSai(format!("tho: chu_ky {chu_ky} s, fps {fps} phải dương, hữu hạn")));
    }
    let n = ((chu_ky * fps).round_ties_even() as usize).max(4);
    let mut cd = ChuyenDong::nghi(k, n, fps as f32, "tho");
    let phan: Vec<(usize, f64)> = [(TenVrm::Spine, 0.3), (TenVrm::Chest, 1.0), (TenVrm::UpperChest, 0.5)]
        .into_iter()
        .filter_map(|(t, h)| Some((tuy(k, t)?, h)))
        .collect();
    let tong: f64 = phan.iter().map(|p| p.1).sum();
    let dau: Vec<usize> = [TenVrm::Neck, TenVrm::Head].into_iter().filter_map(|t| tuy(k, t)).collect();
    let vai: Vec<(f64, usize, Option<usize>)> = [Ben::Trai, Ben::Phai]
        .into_iter()
        .filter_map(|b| Some((dau_ben(b), tuy(k, theo_ben(b, TenVrm::LeftShoulder))?, tuy(k, theo_ben(b, TenVrm::LeftUpperArm)))))
        .collect();
    for f in 0..n {
        let hit = muc_hit(f as f64 / n as f64);
        for &(b, h) in &phan {
            xoay_the_gioi(k, &mut cd, f, b, q_truc(TRAI, -h * NGUC_NO * hit));
        }
        for &b in &dau {
            xoay_the_gioi(k, &mut cd, f, b, q_truc(TRAI, tong * NGUC_NO * hit / dau.len() as f64));
        }
        for &(d, s, tay) in &vai {
            let truc = d * TRUOC; // xoay dương = nâng mỏm vai lên
            xoay_the_gioi(k, &mut cd, f, s, q_truc(truc, VAI_NHO * hit));
            if let Some(t) = tay {
                xoay_the_gioi(k, &mut cd, f, t, q_truc(truc, -0.8 * VAI_NHO * hit));
            }
        }
    }
    cd.lap = true;
    cd.meta.insert("dong_tac".into(), "\"tho\"".into());
    cd.meta.insert("chu_ky".into(), format!("{:?}", n as f64 / fps));
    Ok(DongTacRa { cd, cham: Vec::new(), moc: Vec::new() })
}
