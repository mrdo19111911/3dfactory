//! Chạy có pha bay: hai chân cùng rời đất `ti_le_bay` chu kỳ (tổng hai pha bay); lặp kín, hai chân lệch nửa chu kỳ.
//! Dựng trên các khối của đi bộ (quỹ đạo bước đáp gót–lăn–đẩy mũi, đặt chân IK, thân, tay) với tham số chạy:
//! mỗi chân chạm đất β = 0,5 − ti_le_bay/2 chu kỳ (đáp gót ngắn 0,03); hông thấp nhất giữa pha chạm, cao nhất giữa
//! pha bay: y(t) = −A0 − A1·cos(4π(t − t_giua)), A1 = DAO_DONG, A0 nhỏ nhất để chân với tới đích mọi khung.

use std::f64::consts::PI;

pub(crate) mod co_chan;

use crate::di_bo::chan::{dich_chan_ts, khoang_cham_ts, pha_ben};
use crate::di_bo::tay::{tay_ts, ThamSoTay};
use crate::di_bo::ha_hong::{can_ha_ti_le, DUOI_TOI_DA};
use crate::di_bo::{than::than_nga, CAN};
use crate::kieu::{
    bat, can, dat_chan, dat_tinh_tien_tg, dau_nghi, q_truc, the_gioi_d, theo_ben, xoay_the_gioi, BanChan, Ben, BoKhung, BoSinhDongTac, Chay, ChuyenDong,
    DongTacRa, LoiDong, MoTaThamSo, TenVrm, ThamSo, ThamSoBuoc, LEN, TRAI, TRUOC,
};

const THAM_SO: &[MoTaThamSo] = &[
    MoTaThamSo { ten: "toc_do", nho: 2.5, lon: 5.0, mac_dinh: 3.5, don_vi: "m/s" },
    // Sải (m) đặt trực tiếp — tuỳ chọn, giữ cho tương thích; khoảng THẬT theo khung: [SAI_TI_LE.0, SAI_TI_LE.1] ×
    // dài chân (± `SAI_DUNG_SAI`), trên khung giả 0,82 m ≈ [0,694; 1,402] m. `nho`/`lon` (0,3–3,0) chỉ là khai
    // hiển thị, KHÔNG phải khoảng được nhận (test/kiểm có thể dựa vào, nên giữ nguyên). Không đặt → sải = ti_le_sai × dài chân. mac_dinh 1,0 chỉ để hiển thị (khung giả).
    MoTaThamSo { ten: "sai_buoc", nho: 0.3, lon: 3.0, mac_dinh: 1.0, don_vi: "m (tuỳ chọn)" },
    MoTaThamSo { ten: "ti_le_bay", nho: 0.10, lon: 0.25, mac_dinh: 0.15, don_vi: "chu kỳ" },
    MoTaThamSo { ten: "tai_cho", nho: 0.0, lon: 1.0, mac_dinh: 1.0, don_vi: "bật/tắt" },
    MoTaThamSo { ten: "ti_le_sai", nho: SAI_TI_LE.0, lon: SAI_TI_LE.1, mac_dinh: 1.22, don_vi: "× dài chân" },
];

/// Khoảng sải hợp lệ theo tỉ lệ dài chân (đùi + ống, khung) — quyết định điều phối 2026-12-11: 0,85–1,7 (= 0,7–1,4 m
/// trên khung giả 0,82 m). Dung sai tương đối khi kiểm sải đặt bằng mét (làm tròn: 1,4 m / 0,8203 m = 1,707).
pub const SAI_TI_LE: (f64, f64) = (0.85, 1.7);
pub const SAI_DUNG_SAI: f64 = 0.005;

/// Sải (m) từ tham số: `sai_buoc` (nếu đặt) phải nằm trong khoảng tỉ lệ; không thì `ti_le_sai` × dài chân. Đặt cả
/// hai → `ThamSoSai`.
pub fn sai_tu_tham_so(k: &BoKhung, ts: &ThamSo) -> Result<f64, LoiDong> {
    let (l1, l2) = dai_chan(k, Ben::Trai)?;
    let dai = l1 + l2;
    match (ts.gia_tri.get("sai_buoc"), ts.gia_tri.get("ti_le_sai")) {
        (Some(_), Some(_)) => Err(LoiDong::ThamSoSai("chay: chỉ đặt một trong sai_buoc / ti_le_sai".into())),
        (Some(&s), None) => {
            let (lo, hi) = (SAI_TI_LE.0 * dai * (1.0 - SAI_DUNG_SAI), SAI_TI_LE.1 * dai * (1.0 + SAI_DUNG_SAI));
            if (lo..=hi).contains(&s) {
                Ok(s)
            } else {
                Err(LoiDong::ThamSoSai(format!("chay: sai_buoc {s} m ngoài [{lo:.3}, {hi:.3}] (0,85–1,7 × dài chân {dai:.3} m)")))
            }
        }
        _ => Ok(ts.lay(&THAM_SO[4]) * dai),
    }
}

/// Pha đáp gót khi chạy (chu kỳ).
pub const DAP_GOT_CHAY: f64 = 0.03;
/// Góc gối tuyệt đối tối đa trong pha chạm khi tính độ hạ hông (rad) — đặt gối lúc đáp ~ 22°.
pub const GOI_DAP: f64 = 22.0 * PI / 180.0;
/// Nửa biên độ nhấp nhô của hông (m).
pub const DAO_DONG: f64 = 0.035;
/// Thân ngả ra trước (rad), xoay / nghiêng hông (rad), lắc ngang (m), bề ngang đặt chân (tỉ lệ nghỉ).
pub const NGA_CHAY: f64 = 6.0 * PI / 180.0;
pub const XOAY_CHAY: f64 = 6.0 * PI / 180.0;
pub const NGHIENG_CHAY: f64 = 3.0 * PI / 180.0;
pub const LAC_CHAY: f64 = 0.012;
pub const HEP_CHAY: f64 = 0.4;
/// Tay khi chạy: khuỷu gập ~85°, vung 25°, nắm hờ hơn khi đi.
pub const TAY_CHAY: ThamSoTay = ThamSoTay {
    ngoai: 12.0 * PI / 180.0,
    vung: 25.0 * PI / 180.0,
    lech_vung: 0.0,
    khuyu_nen: 85.0 * PI / 180.0,
    khuyu_vung: 10.0 * PI / 180.0,
    nam_nen: 0.45,
    nam_vung: 0.05,
};

impl BoSinhDongTac for Chay {
    fn ten(&self) -> &'static str {
        "chay"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        chay(khung, ts)
    }
}

/// Tham số quỹ đạo bước khi chạy với tỉ lệ bay `bay`: chạm β = 0,5 − bay/2 (gồm đáp gót `DAP_GOT_CHAY`).
pub fn tham_so_buoc_chay(bay: f64) -> ThamSoBuoc {
    let c = 0.5 - bay / 2.0 - DAP_GOT_CHAY;
    ThamSoBuoc {
        ti_le_cham: c,
        truoc: c - DAP_GOT_CHAY + 0.02,
        phang: 0.10 * c,
        dap_got: DAP_GOT_CHAY,
        nhac: 0.10,
        goc_nhon: 45.0,
        goc_ngua: 8.0,
        tha_ngon: 0.5,
    }
}

/// Số khung chẵn ≥ 8: 2·round(S·fps/v), chỉnh ±2 khung để tốc độ thật vẫn trong [2,5; 5] m/s khi làm được.
pub fn so_khung_chay(toc_do: f64, sai_buoc: f64, fps: f64) -> usize {
    let mut n = (2.0 * (sai_buoc * fps / toc_do).round_ties_even()).max(8.0);
    let v = |n: f64| 2.0 * sai_buoc * fps / n;
    if v(n) < THAM_SO[0].nho && v(n - 2.0) <= THAM_SO[0].lon && n > 8.0 {
        n -= 2.0;
    } else if v(n) > THAM_SO[0].lon && v(n + 2.0) >= THAM_SO[0].nho {
        n += 2.0;
    }
    n as usize
}

/// Hông: xoay quanh trục đứng + nghiêng + lắc ngang (chưa có nhấp nhô). Trả (xoay, nghiêng) cho thân.
fn hong_chay(k: &BoKhung, cd: &mut ChuyenDong, t: &[f64]) -> Result<(Vec<f64>, Vec<f64>), LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let mut ra = (Vec::new(), Vec::new());
    for (f, &t) in t.iter().enumerate() {
        let (x, n) = (-XOAY_CHAY * (2.0 * PI * t).cos(), -NGHIENG_CHAY * (2.0 * PI * (t - 0.2)).cos());
        xoay_the_gioi(k, cd, f, h, q_truc(LEN, x) * q_truc(TRUOC, -n));
        dat_tinh_tien_tg(k, cd, f, h, LAC_CHAY * (2.0 * PI * (t - 0.3)).cos() * TRAI);
        ra.0.push(x);
        ra.1.push(n);
    }
    Ok(ra)
}

/// Hai độ dài đoạn chân (đùi, ống) lúc nghỉ.
fn dai_chan(k: &BoKhung, ben: Ben) -> Result<(f64, f64), LoiDong> {
    let p = |t: TenVrm| Ok::<_, LoiDong>(dau_nghi(k, bat(k, theo_ben(ben, t))?));
    let (a, b, c) = (p(TenVrm::LeftUpperLeg)?, p(TenVrm::LeftLowerLeg)?, p(TenVrm::LeftFoot)?);
    Ok(((b - a).length(), (c - b).length()))
}

/// Pha `u` (đã cộng lệch bên) có nằm trong pha chạm [1 − đáp gót, 1) ∪ [0, chạm) không.
fn la_cham(u: f64, tb: &ThamSoBuoc) -> bool {
    let u = u.rem_euclid(1.0);
    u >= 1.0 - tb.dap_got - 1e-9 || u < tb.ti_le_cham
}

/// Nhấp nhô hông (xem doc đầu file): A0 nhỏ nhất để trong PHA CHẠM chân không duỗi quá gối `GOI_DAP` (chân vung
/// được kéo về sau, `keo_chan_vung`). Trả A0 (m).
fn nhap_nho(k: &BoKhung, cd: &mut ChuyenDong, dich: &[(Ben, BanChan)], t: &[f64], tb: &ThamSoBuoc) -> Result<f64, LoiDong> {
    let h = bat(k, TenVrm::Hips)?;
    let t_giua = (tb.ti_le_cham - tb.dap_got) / 2.0;
    let song: Vec<f64> = t.iter().map(|&t| DAO_DONG * (4.0 * PI * (t - t_giua)).cos()).collect();
    let mut a0 = f64::NEG_INFINITY;
    for (b, d) in dich {
        let (l1, l2) = dai_chan(k, *b)?;
        let ti_le = (l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * GOI_DAP.cos()).sqrt() / (l1 + l2);
        let can = can_ha_ti_le(k, cd, &[(*b, d.clone())], ti_le)?;
        for (f, (c, s)) in can.iter().zip(&song).enumerate() {
            if la_cham(pha_ben(*b, t[f]), tb) {
                a0 = a0.max(c - s);
            }
        }
    }
    if !a0.is_finite() {
        return Err(LoiDong::ThamSoSai("chay: không tính được độ hạ hông".into()));
    }
    for (f, s) in song.iter().enumerate() {
        dat_tinh_tien_tg(k, cd, f, h, -(a0 + s) * LEN);
    }
    Ok(a0)
}

/// Chân VUNG có đích cổ chân xa hơn tầm với: kéo đích về phía khớp háng bằng hàm bão hoà mềm (C², bắt đầu từ
/// `MEM` × tầm) để không duỗi quá `DUOI_TOI_DA`. Pha chạm giữ nguyên (không đổi điểm tì).
fn keo_chan_vung(k: &BoKhung, cd: &ChuyenDong, dich: &mut [(Ben, BanChan)], t: &[f64], tb: &ThamSoBuoc) -> Result<(), LoiDong> {
    const MEM: f64 = 0.9;
    for (b, d) in dich.iter_mut() {
        let (l1, l2) = dai_chan(k, *b)?;
        let (tam, iu) = ((l1 + l2) * DUOI_TOI_DA, bat(k, theo_ben(*b, TenVrm::LeftUpperLeg))?);
        let mem = MEM * tam;
        for f in 0..cd.so_khung {
            if la_cham(pha_ben(*b, t[f]), tb) {
                continue;
            }
            let hong = the_gioi_d(k, cd, f)[iu].w_axis.truncate();
            let v = d.co_chan[f] - hong;
            let x = v.length();
            if x > mem {
                let y = mem + (tam - mem) * ((x - mem) / (tam - mem)).tanh();
                d.co_chan[f] = hong + v * (y / x);
            }
        }
    }
    Ok(())
}

fn ghi_meta(cd: &mut ChuyenDong, v: f64, s: f64, bay: f64, tai_cho: bool, a0: f64, tb: &ThamSoBuoc) {
    let so = |x: f64| format!("{x:?}");
    for (k, x) in [
        ("dong_tac", "\"chay\"".to_string()),
        ("toc_do", so(v)),
        ("sai_buoc", so(s)),
        ("ti_le_bay", so(bay)),
        ("tai_cho", tai_cho.to_string()),
        ("ha_hong", so(a0)),
        ("dao_dong_hong", so(DAO_DONG)),
        ("ti_le_cham", so(tb.ti_le_cham)),
        ("ti_le_phang", so(tb.phang)),
        ("ti_le_dap_got", so(tb.dap_got)),
        ("quang_duong_chu_ky", so(2.0 * s)),
        ("pha", "\"t = khung/F; t = 0 bàn chân trái vừa đặt phẳng, chân phải lệch 0,5\"".to_string()),
    ] {
        cd.meta.insert(k.to_string(), x);
    }
}

/// Một chu kỳ chạy (số khung chẵn), khoảng chạm theo pha. Tham số ngoài [nho, lon] → `ThamSoSai`.
pub fn chay(k: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
    ts.kiem(THAM_SO)?;
    can(k, CAN, "chay")?;
    let (v, s, bay) = (ts.lay(&THAM_SO[0]), sai_tu_tham_so(k, ts)?, ts.lay(&THAM_SO[2]));
    let tai_cho = ts.lay(&THAM_SO[3]) >= 0.5;
    let n = so_khung_chay(v, s, ts.fps);
    if n > 100_000 {
        return Err(LoiDong::ThamSoSai("chay: quá nhiều khung".into()));
    }
    let tb = tham_so_buoc_chay(bay);
    let t: Vec<f64> = (0..n).map(|f| f as f64 / n as f64).collect();
    let t_than: Vec<f64> = t.iter().map(|x| x + tb.dap_got).collect();
    let mut cd = ChuyenDong::nghi(k, n, ts.fps as f32, "chay");
    let (xoay, nghieng) = hong_chay(k, &mut cd, &t_than)?;
    than_nga(k, &mut cd, &xoay, &nghieng, NGA_CHAY)?;
    let mut dich: Vec<(Ben, BanChan)> = [Ben::Trai, Ben::Phai]
        .into_iter()
        .map(|b| Ok((b, dich_chan_ts(k, b, &t, s, &tb, HEP_CHAY)?)))
        .collect::<Result<_, LoiDong>>()?;
    let a0 = nhap_nho(k, &mut cd, &dich, &t, &tb)?;
    keo_chan_vung(k, &cd, &mut dich, &t, &tb)?;
    for (b, d) in dich.iter_mut() {
        co_chan::chinh_co_chan(k, &cd, *b, d, &t, &tb)?;
    }
    for (b, d) in &dich {
        dat_chan(k, &mut cd, *b, &d.co_chan, Some(&d.d_ban), Some(&d.d_ngon))?;
    }
    tay_ts(k, &mut cd, &t_than, &TAY_CHAY)?;
    let toc_thuc = 2.0 * s * ts.fps / n as f64;
    if !tai_cho {
        let mut goc = bat(k, TenVrm::Hips)?;
        while let Some(c) = k.xuong[goc].cha {
            goc = c;
        }
        for f in 0..n {
            let o = cd.o(f, goc);
            cd.tinh_tien[o] = (cd.tinh_tien[o].as_dvec3() + TRUOC * (toc_thuc * f as f64 / ts.fps)).as_vec3();
        }
    }
    cd.lap = true;
    ghi_meta(&mut cd, toc_thuc, s, bay, tai_cho, a0, &tb);
    let cham = [Ben::Trai, Ben::Phai].into_iter().flat_map(|b| khoang_cham_ts(k, b, &t, &tb)).collect();
    let moc = [Ben::Trai, Ben::Phai]
        .iter()
        .map(|&b| (format!("dap_{}", if b == Ben::Trai { "trai" } else { "phai" }), ((1.0 - tb.dap_got - pha_ben(b, 0.0)).rem_euclid(1.0)) * n as f64 / ts.fps))
        .collect();
    Ok(DongTacRa { cd, cham, moc })
}
