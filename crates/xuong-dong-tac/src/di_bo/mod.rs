//! Đi bộ có đáp gót — port `bo_xuong/_dong_di.py` (mỗi file con một hàm như bản Python).
//! Meta ghi như Python: dong_tac, toc_do, sai_buoc, tai_cho, ha_hong, ti_le_cham, ti_le_phang, ti_le_dap_got,
//! quang_duong_chu_ky, pha (giá trị JSON).

pub mod bien_chan;
pub mod chan;
pub(crate) mod dat_nhanh;
#[cfg(test)]
mod kiem_trung_bit;
pub mod goi_tru;
pub mod ha_hong;
pub mod hong;
pub mod tay;
pub mod than;

use crate::kieu::{
    can, BanChan, Ben, BoKhung, BoSinhDongTac, ChuyenDong, DiBo, DongTacRa, LoiDong, MoTaThamSo, TenVrm,
    ThamSo, ThamSoBuoc, ThamSoDiBo, TRUOC,
};
use chan::{TI_LE_CHAM, TI_LE_DAP_GOT, TI_LE_PHANG};

/// Hông, thân và tay chạy sớm chừng này (mốc của chúng là lúc GÓT chạm đất, không phải lúc bàn chân phẳng).
pub const PHA_THAN: f64 = TI_LE_DAP_GOT;

const THAM_SO: &[MoTaThamSo] = &[
    MoTaThamSo { ten: "toc_do", nho: 0.3, lon: 2.5, mac_dinh: 1.2, don_vi: "m/s" },
    MoTaThamSo { ten: "sai_buoc", nho: 0.3, lon: 1.0, mac_dinh: 0.65, don_vi: "m" },
    MoTaThamSo { ten: "tai_cho", nho: 0.0, lon: 1.0, mac_dinh: 1.0, don_vi: "bật/tắt" },
    MoTaThamSo { ten: "goi_tru", nho: 0.0, lon: 1.0, mac_dinh: 0.0, don_vi: "bật/tắt" },
    MoTaThamSo { ten: "giu_co_chan", nho: 0.0, lon: 1.0, mac_dinh: 0.0, don_vi: "bật/tắt" },
];

/// Xương bắt buộc (như `CAN` Python).
pub const CAN: &[TenVrm] = {
    use TenVrm::*;
    &[Hips, Spine, Chest, Head, LeftUpperArm, LeftLowerArm, LeftHand, LeftUpperLeg, LeftLowerLeg, LeftFoot,
      RightUpperArm, RightLowerArm, RightHand, RightUpperLeg, RightLowerLeg, RightFoot]
};

impl BoSinhDongTac for DiBo {
    fn ten(&self) -> &'static str {
        "di_bo"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO)?;
        let p = ThamSoDiBo {
            toc_do: ts.lay(&THAM_SO[0]),
            sai_buoc: ts.lay(&THAM_SO[1]),
            fps: ts.fps,
            tai_cho: ts.lay(&THAM_SO[2]) >= 0.5,
            goi_tru: ts.lay(&THAM_SO[3]) >= 0.5,
        };
        if ts.lay(&THAM_SO[4]) >= 0.5 { di_bo_giu_co_chan(khung, &p) } else { di_bo(khung, &p) }
    }
}

/// Số khung chẵn ≥ 8 để hai chân lệch đúng nửa chu kỳ: 2·round(2·S/v·fps/2) (làm tròn nửa về chẵn như Python).
pub fn so_khung(toc_do: f64, sai_buoc: f64, fps: f64) -> usize {
    (2.0 * (2.0 * sai_buoc / toc_do * fps / 2.0).round_ties_even()).max(8.0) as usize
}

fn kiem_tham_so(ts: &ThamSoDiBo) -> Result<(), LoiDong> {
    let duong = |x: f64| x.is_finite() && x > 0.0;
    if !duong(ts.toc_do) || !duong(ts.sai_buoc) || !duong(ts.fps) {
        return Err(LoiDong::ThamSoSai(format!(
            "di_bo: toc_do {}, sai_buoc {}, fps {} phải dương, hữu hạn",
            ts.toc_do, ts.sai_buoc, ts.fps
        )));
    }
    if so_khung(ts.toc_do, ts.sai_buoc, ts.fps) > 100_000 {
        return Err(LoiDong::ThamSoSai("di_bo: quá nhiều khung (toc_do quá nhỏ so với fps)".into()));
    }
    Ok(())
}

/// Meta như Python (giá trị JSON).
fn ghi_meta(cd: &mut ChuyenDong, ts: &ThamSoDiBo, toc_thuc: f64, ha: f64) {
    let so = |x: f64| format!("{x:?}");
    let ds = [
        ("dong_tac", "\"di_bo\"".to_string()),
        ("toc_do", so(toc_thuc)),
        ("sai_buoc", so(ts.sai_buoc)),
        ("tai_cho", ts.tai_cho.to_string()),
        ("ha_hong", so(ha)),
        ("ti_le_cham", so(TI_LE_CHAM)),
        ("ti_le_phang", so(TI_LE_PHANG)),
        ("ti_le_dap_got", so(TI_LE_DAP_GOT)),
        ("quang_duong_chu_ky", so(2.0 * ts.sai_buoc)),
        ("pha", "\"t = khung/F; t = 0 bàn chân trái vừa đặt phẳng (gót chạm đất từ t = 1 − ti_le_dap_got), chân phải lệch 0,5\"".to_string()),
    ];
    for (k, v) in ds {
        cd.meta.insert(k.to_string(), v);
    }
}

/// Sinh một chu kỳ đi bộ lặp kín (số khung chẵn), khoảng chạm gót/đế/đầu ngón hai chân.
/// Thứ tự như Python: hông → thân → đích chân → hạ hông → (gối trụ, tuỳ chọn) → đặt chân → tay → tiến gốc.
pub fn di_bo(k: &BoKhung, ts: &ThamSoDiBo) -> Result<DongTacRa, LoiDong> {
    di_bo_buoc(k, ts, &chan::tham_so_buoc())
}

/// Tuỳ chọn `giu_co_chan` (luật chung, tắt = y Python): thử `phang` (lúc gót bắt đầu nhấc) giảm dần 0,30 → 0,05
/// (bước 0,05) cho tới khi chân (đùi, ống, bàn, ngón) 0 khung vượt giới hạn > 0,5° — gót nhấc sớm thì bàn chân chúc
/// sớm, cổ chân bớt gập mu. 0,30 đã đạt thì kết quả trùng `di_bo` từng bit. Không đạt ở 0,05 thì trả bản 0,05, meta
/// `giu_co_chan_ton` = độ vượt còn lại.
pub fn di_bo_giu_co_chan(k: &BoKhung, ts: &ThamSoDiBo) -> Result<DongTacRa, LoiDong> {
    use crate::kieu::{bang_gioi_han, kiem_chuyen_dong};
    let bang: Vec<_> = bang_gioi_han()
        .into_iter()
        .filter(|g| matches!(g.ten.ten().trim_start_matches("left").trim_start_matches("right"), "UpperLeg" | "LowerLeg" | "Foot" | "Toes"))
        .collect();
    let nen = dung_nen(k, ts)?;
    for (i, phang) in [0.30, 0.25, 0.20, 0.15, 0.10, 0.05].into_iter().enumerate() {
        let tb = ThamSoBuoc { phang, ..chan::tham_so_buoc() };
        let (cd, ha) = dung_chan(k, ts, &tb, &nen)?;
        let vuot = kiem_chuyen_dong(k, &cd, &bang).iter().map(|v| v.do_vuot).fold(0.0, f64::max);
        // Chỉ bản được giữ (đạt, hoặc bản cuối) mới cần tay + meta; bản bị bỏ chỉ cần số vượt của chân.
        if vuot <= 0.5 || i == 5 {
            let mut r = hoan_tat(k, ts, &tb, &nen, cd, ha)?;
            r.cd.meta.insert("ti_le_phang".into(), format!("{phang:?}"));
            r.cd.meta.insert("giu_co_chan_ton".into(), format!("{vuot:?}"));
            return Ok(r);
        }
    }
    Err(LoiDong::ThamSoSai("di_bo: không dựng được".into()))
}

/// Phần không phụ thuộc quỹ đạo bước `tb`: pha, hông, thân (dựng một lần, các lần thử `phang` dùng chung).
struct Nen {
    t: Vec<f64>,
    t_than: Vec<f64>,
    cd: ChuyenDong,
}

fn dung_nen(k: &BoKhung, ts: &ThamSoDiBo) -> Result<Nen, LoiDong> {
    can(k, CAN, "di_bo")?;
    kiem_tham_so(ts)?;
    let n = so_khung(ts.toc_do, ts.sai_buoc, ts.fps);
    let t: Vec<f64> = (0..n).map(|f| f as f64 / n as f64).collect();
    let t_than: Vec<f64> = t.iter().map(|x| x + PHA_THAN).collect();
    let mut cd = ChuyenDong::nghi(k, n, ts.fps as f32, "di_bo");
    let (xoay, nghieng) = hong::hong(k, &mut cd, &t_than, (ts.sai_buoc / 0.65).min(1.5))?;
    than::than(k, &mut cd, &xoay, &nghieng)?;
    Ok(Nen { t, t_than, cd })
}

/// Chân xong (đích → hạ hông → gối trụ → đặt chân → biên chân) trên bản sao của nền. Trả (chuyển động, hạ hông).
fn dung_chan(k: &BoKhung, ts: &ThamSoDiBo, tb: &ThamSoBuoc, nen: &Nen) -> Result<(ChuyenDong, f64), LoiDong> {
    let (t, mut cd) = (&nen.t, nen.cd.clone());
    let mut dich: Vec<(Ben, BanChan)> =
        [Ben::Trai, Ben::Phai].into_iter().map(|b| Ok((b, chan::dich_chan_ts(k, b, t, ts.sai_buoc, tb, chan::HEP_CHAN)?))).collect::<Result<_, LoiDong>>()?;
    let ha = ha_hong::ha_hong(k, &mut cd, &dich)?;
    if ts.goi_tru {
        goi_tru::goi_tru(k, &mut cd, &dich, t)?;
    }
    for (b, d) in &dich {
        dat_nhanh::dat_chan_nhanh(k, &mut cd, *b, d)?;
    }
    bien_chan::chinh_bien_chan(k, &mut cd, &mut dich, t, tb)?;
    Ok((cd, ha))
}

/// Như `di_bo` với tham số quỹ đạo bước `tb` (dùng cho `di_bo_giu_co_chan`).
pub fn di_bo_buoc(k: &BoKhung, ts: &ThamSoDiBo, tb: &ThamSoBuoc) -> Result<DongTacRa, LoiDong> {
    let nen = dung_nen(k, ts)?;
    let (cd, ha) = dung_chan(k, ts, tb, &nen)?;
    hoan_tat(k, ts, tb, &nen, cd, ha)
}

/// Tay, tiến gốc, meta, khoảng chạm trên chân đã xong.
fn hoan_tat(k: &BoKhung, ts: &ThamSoDiBo, tb: &ThamSoBuoc, nen: &Nen, mut cd: ChuyenDong, ha: f64) -> Result<DongTacRa, LoiDong> {
    let (t, t_than, n) = (&nen.t, &nen.t_than, nen.t.len());
    tay::tay(k, &mut cd, t_than)?;
    let toc_thuc = 2.0 * ts.sai_buoc * ts.fps / n as f64;
    if !ts.tai_cho {
        let mut goc = crate::kieu::bat(k, TenVrm::Hips)?;
        while let Some(c) = k.xuong[goc].cha {
            goc = c;
        }
        for f in 0..n {
            let o = cd.o(f, goc);
            cd.tinh_tien[o] = (cd.tinh_tien[o].as_dvec3() + TRUOC * (toc_thuc * f as f64 / ts.fps)).as_vec3();
        }
    }
    cd.lap = true;
    ghi_meta(&mut cd, ts, toc_thuc, ha);
    let cham = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| chan::khoang_cham_ts(k, b, &t, tb)).collect();
    Ok(DongTacRa { cd, cham, moc: Vec::new() })
}
