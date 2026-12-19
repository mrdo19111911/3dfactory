//! Đích cổ chân trong hệ máy chạy bộ + hướng bàn chân/ngón chân cho một bên, và khoảng chạm của các điểm tì.
//! Port `_dich_chan` của `_dong_di.py`.

use crate::kieu::{
    ban_chan_tu_mui, diem_de, mui_nghi, quy_dao_buoc, theo_ben, tuy, BanChan, Ben, BoKhung, KhoangCham, LoiDong,
    TenVrm, ThamSoBuoc, DIEM_DAU_NGON, DIEM_DE, DIEM_GOT, LEN, TRUOC,
};

/// Phần chu kỳ (tính từ lúc bàn chân đặt phẳng) mũi bàn chân nằm trên đất.
pub const TI_LE_CHAM: f64 = 0.53;
/// Phần cuối chu kỳ gót đã chạm đất, bàn chân đang lăn quanh gót tới phẳng.
pub const TI_LE_DAP_GOT: f64 = 0.09;
/// Phần đầu chu kỳ cả bàn chân phẳng; sau đó gót nhấc dần, mũi vẫn bám.
pub const TI_LE_PHANG: f64 = 0.30;
/// Lúc bàn chân vừa đặt phẳng, mũi ở trước vị trí nghỉ = tỉ lệ này × sải bước.
pub const DAT_TRUOC: f64 = 0.33;
/// Bề ngang đặt chân = tỉ lệ này × bề ngang lúc nghỉ.
pub const HEP_CHAN: f64 = 0.6;

/// Tham số `quy_dao_buoc` của dáng đi (các tham số khác giữ mặc định Python).
pub fn tham_so_buoc() -> ThamSoBuoc {
    ThamSoBuoc { ti_le_cham: TI_LE_CHAM, truoc: DAT_TRUOC, phang: TI_LE_PHANG, dap_got: TI_LE_DAP_GOT, ..Default::default() }
}

/// Pha chân bên `ben` khi pha chu kỳ là `t` (chân phải lệch 0,5).
pub fn pha_ben(ben: Ben, t: f64) -> f64 {
    match ben {
        Ben::Trai => t,
        Ben::Phai => t + 0.5,
    }
}

/// Pha `t[f]` (chân phải lệch 0,5), sải bước `sai_buoc` (m) → đích bàn chân mỗi khung.
pub fn dich_chan(k: &BoKhung, ben: Ben, t: &[f64], sai_buoc: f64) -> Result<BanChan, LoiDong> {
    dich_chan_ts(k, ben, t, sai_buoc, &tham_so_buoc(), HEP_CHAN)
}

/// Như `dich_chan` với tham số quỹ đạo `ts` và bề ngang đặt chân `hep` (tỉ lệ bề ngang nghỉ) — dùng chung cho chạy.
pub fn dich_chan_ts(k: &BoKhung, ben: Ben, t: &[f64], sai_buoc: f64, ts: &ThamSoBuoc, hep: f64) -> Result<BanChan, LoiDong> {
    let u: Vec<f64> = t.iter().map(|&t| pha_ben(ben, t)).collect();
    let mui0 = mui_nghi(k, ben)?;
    let q = quy_dao_buoc(&u, sai_buoc, diem_de(k, ben)?.got.vi_tri - mui0, ts);
    let mui: Vec<_> = (0..u.len())
        .map(|f| {
            let mut m = mui0 + q.tien[f] * TRUOC + q.ho[f] * LEN;
            m.x = hep * mui0.x;
            m
        })
        .collect();
    ban_chan_tu_mui(k, ben, &mui, &q.goc, &q.bam)
}

/// Khung đầu và khung cuối (tính cả) của cung liên tục các khung thoả `cham` trên vòng lặp; tu > den = vắt qua mối
/// lặp. Không khung nào → None; mọi khung → (0, F − 1).
fn cung(cham: &[bool]) -> Option<(usize, usize)> {
    let n = cham.len();
    if !cham.iter().any(|&c| c) {
        return None;
    }
    if cham.iter().all(|&c| c) {
        return Some((0, n - 1));
    }
    let tu = (0..n).find(|&f| cham[f] && !cham[(f + n - 1) % n])?;
    let den = (0..n).map(|i| (tu + i) % n).take_while(|&f| cham[f]).last()?;
    Some((tu, den))
}

/// Khoảng chạm của chân `ben` theo pha `t[f]`: gót u ∈ [1 − đáp gót, 1) ∪ [0, phẳng); đế và đầu ngón u ∈ [0, chạm)
/// khi có Toes (ngón nằm phẳng lúc đẩy mũi); không Toes thì đế (gắn Foot) chỉ tính u ∈ [0, phẳng) vì bàn chân quay
/// quanh mũi khi đẩy. Biên lấy như `do_ban_chan` của test Python (ε = 1e-9).
pub fn khoang_cham(k: &BoKhung, ben: Ben, t: &[f64]) -> Vec<KhoangCham> {
    khoang_cham_ts(k, ben, t, &tham_so_buoc())
}

/// Như `khoang_cham` với tham số quỹ đạo `ts` (dùng chung cho chạy).
pub fn khoang_cham_ts(k: &BoKhung, ben: Ben, t: &[f64], ts: &ThamSoBuoc) -> Vec<KhoangCham> {
    let u: Vec<f64> = t.iter().map(|&t| pha_ben(ben, t).rem_euclid(1.0)).collect();
    let e = 1e-9;
    let co_ngon = tuy(k, theo_ben(ben, TenVrm::LeftToes)).is_some();
    let het_de = if co_ngon { ts.ti_le_cham } else { ts.phang };
    let mut ds = vec![
        (DIEM_GOT, u.iter().map(|&u| u >= 1.0 - ts.dap_got - e || u < ts.phang - e).collect::<Vec<_>>()),
        (DIEM_DE, u.iter().map(|&u| u < het_de - e).collect()),
    ];
    if co_ngon {
        ds.push((DIEM_DAU_NGON, u.iter().map(|&u| u < ts.ti_le_cham - e).collect()));
    }
    ds.into_iter()
        .filter_map(|(diem, c)| cung(&c).map(|(tu, den)| KhoangCham { ben, diem, tu, den }))
        .collect()
}
