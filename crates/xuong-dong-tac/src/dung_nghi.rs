//! Đứng nghỉ có sức nặng: dồn trọng một chân (contrapposto) — hông nghiêng 3–8°, vai nghiêng ngược dấu, gối chân nghỉ
//! 10–25° — kèm đung đưa trọng tâm chậm; lặp kín.
//!
//! Cách dựng (mỗi khung, pha t): hông nghiêng α quanh TRUOC (bên chân nghỉ hạ xuống), dời ngang D + đung đưa
//! A·(±sin 2πt·TRAI + ½·cos 2πt·TRUOC) (± theo bên trụ), hạ/nâng để gối trụ đúng `GOI_TRU` (3°); cột sống + ngực nghiêng ngược −(α + α/2)
//! nên vai nghiêng −α/2; cổ + đầu bù +α/2 cho đầu thẳng; tay buông. Chân trụ đặt đúng chỗ nghỉ; chân nghỉ đặt cố định
//! (trước 6 cm, ra ngoài 2 cm, nhón gót nếu cần) sao cho gối nó = `GOI_NGHI` (17°) ở tư thế trung bình.
//! D lặp 4 vòng để trọng tâm XẤP XỈ (`trong_tam_xap_xi`, tính trong src — crate này không phụ thuộc `xuong-dong-do`)
//! rơi vào giữa gót–đế chân trụ.

mod xoan;

use std::f64::consts::PI;

use crate::di_bo::tay::{tay_ts, ThamSoTay};
use crate::kieu::{
    ban_chan_tu_mui, bat, can, dat_chan_goi, dat_tinh_tien_tg, dau_ben, dau_nghi, diem_de, mui_nghi, q_truc, the_gioi_d,
    theo_ben, tuy, xoay_the_gioi, BanChan, Ben, BoKhung, BoSinhDongTac, ChuyenDong, DongTacRa, DungNghi, KhoangCham,
    LoiDong, MoTaThamSo, TenVrm, ThamSo, DichChan, DIEM_DAU_NGON, DIEM_DE, DIEM_GOT, LEN, M3, TRAI, TRUOC, V3,
};

/// Gối chân trụ và chân nghỉ (rad).
pub const GOI_TRU: f64 = 3.0 * PI / 180.0;
pub const GOI_NGHI: f64 = 17.0 * PI / 180.0;
/// Tay buông khi đứng.
pub const TAY_NGHI: ThamSoTay =
    ThamSoTay { ngoai: 8.0 * PI / 180.0, vung: 0.0, lech_vung: 0.0, khuyu_nen: 12.0 * PI / 180.0, khuyu_vung: 0.0, nam_nen: 0.2, nam_vung: 0.0 };

/// Khối đoạn (tỉ lệ khối cơ thể, de Leva 1996 nữ) gán cho khối tâm = trung điểm đầu–đuôi xương VRM. Xấp xỉ thô.
const KHOI: [(TenVrm, f64); 17] = {
    use TenVrm::*;
    [(Hips, 0.1247), (Spine, 0.1465), (Chest, 0.1545), (Head, 0.0668), (LeftUpperArm, 0.0255), (LeftLowerArm, 0.0138),
     (LeftHand, 0.0056), (LeftUpperLeg, 0.1478), (LeftLowerLeg, 0.0481), (LeftFoot, 0.0129), (RightUpperArm, 0.0255),
     (RightLowerArm, 0.0138), (RightHand, 0.0056), (RightUpperLeg, 0.1478), (RightLowerLeg, 0.0481), (RightFoot, 0.0129),
     (UpperChest, 0.0)]
};

/// Trọng tâm XẤP XỈ (thế giới) ở khung `f`: Σ khối·trung điểm xương / Σ khối (xương thiếu bỏ qua).
pub fn trong_tam_xap_xi(k: &BoKhung, cd: &ChuyenDong, f: usize) -> V3 {
    let w = the_gioi_d(k, cd, f);
    let (mut s, mut m) = (V3::ZERO, 0.0);
    for (t, khoi) in KHOI {
        if let Some(i) = tuy(k, t) {
            s += khoi * (w[i].w_axis.truncate() + w[i].y_axis.truncate() * (0.5 * k.xuong[i].dai as f64));
            m += khoi;
        }
    }
    s / m.max(1e-12)
}

/// Khoảng háng → cổ chân ứng với góc gối `goc` (rad) của chân `ben`.
pub fn tam_chan(k: &BoKhung, ben: Ben, goc: f64) -> Result<f64, LoiDong> {
    let p = |t: TenVrm| Ok::<_, LoiDong>(dau_nghi(k, bat(k, theo_ben(ben, t))?));
    let (a, b, c) = (p(TenVrm::LeftUpperLeg)?, p(TenVrm::LeftLowerLeg)?, p(TenVrm::LeftFoot)?);
    let (l1, l2) = ((b - a).length(), (c - b).length());
    Ok((l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * goc.cos()).sqrt())
}

const THAM_SO: &[MoTaThamSo] = &[
    MoTaThamSo { ten: "ben_tru", nho: 0.0, lon: 1.0, mac_dinh: 0.0, don_vi: "0 trái / 1 phải" },
    MoTaThamSo { ten: "nghieng_hong", nho: 3.0, lon: 8.0, mac_dinh: 5.0, don_vi: "độ" },
    MoTaThamSo { ten: "dung_dua", nho: 0.0, lon: 0.03, mac_dinh: 0.01, don_vi: "m" },
    MoTaThamSo { ten: "chu_ky", nho: 2.0, lon: 10.0, mac_dinh: 6.0, don_vi: "s" },
];

impl BoSinhDongTac for DungNghi {
    fn ten(&self) -> &'static str {
        "dung_nghi"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        crate::di_bo::CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO)?;
        dung_nghi(khung, ts)
    }
}

/// Tham số đã đọc.
struct Dung {
    tru: Ben,
    nghi: Ben,
    s: f64,
    alpha: f64,
    a: f64,
    n: usize,
    fps: f64,
}

/// Dựng clip với dời hông `d` (ngang) và đích bàn chân nghỉ cố định `chan_nghi` (một khung, lặp cho mọi khung).
fn dung(k: &BoKhung, p: &Dung, d: V3, chan_nghi: &BanChan) -> Result<ChuyenDong, LoiDong> {
    let mut cd = ChuyenDong::nghi(k, p.n, p.fps as f32, "dung_nghi");
    let h = bat(k, TenVrm::Hips)?;
    let a_tru = dau_nghi(k, bat(k, theo_ben(p.tru, TenVrm::LeftFoot))?);
    let i_u = bat(k, theo_ben(p.tru, TenVrm::LeftUpperLeg))?;
    let d3 = tam_chan(k, p.tru, GOI_TRU)?;
    let than: Vec<usize> = [TenVrm::Spine, TenVrm::Chest].into_iter().filter_map(|t| tuy(k, t)).collect();
    let dau: Vec<usize> = [TenVrm::Neck, TenVrm::Head].into_iter().filter_map(|t| tuy(k, t)).collect();
    let beta = 0.5 * p.alpha;
    for f in 0..p.n {
        let t = 2.0 * PI * f as f64 / p.n as f64;
        xoay_the_gioi(k, &mut cd, f, h, q_truc(TRUOC, p.s * p.alpha));
        dat_tinh_tien_tg(k, &mut cd, f, h, d + p.a * (p.s * t.sin() * TRAI + 0.5 * t.cos() * TRUOC));
        for &b in &than {
            xoay_the_gioi(k, &mut cd, f, b, q_truc(TRUOC, -p.s * (p.alpha + beta) / than.len() as f64));
        }
        for &b in &dau {
            xoay_the_gioi(k, &mut cd, f, b, q_truc(TRUOC, p.s * beta / dau.len() as f64));
        }
        let v = the_gioi_d(k, &cd, f)[i_u].w_axis.truncate() - a_tru;
        let dy = (d3 * d3 - v.x * v.x - v.z * v.z).max(0.0).sqrt() - v.y;
        dat_tinh_tien_tg(k, &mut cd, f, h, dy * LEN);
    }
    let lap = |v: V3| vec![v; p.n];
    let lap_m = |m: M3| vec![m; p.n];
    dat_chan_goi(k, &mut cd, p.tru, &lap(a_tru), Some(&lap_m(M3::IDENTITY)), Some(&lap_m(M3::IDENTITY)), TRUOC)?;
    let (c, b, ng) = (chan_nghi.co_chan[0], chan_nghi.d_ban[0], chan_nghi.d_ngon[0]);
    dat_chan_goi(k, &mut cd, p.nghi, &lap(c), Some(&lap_m(b)), Some(&lap_m(ng)), TRUOC)?;
    // Xoắn cổ chân: hướng gối quay quanh phương đứng vừa đủ để xoắn trong biên (xem `xoan.rs`); ghi mức vào meta.
    let dich_tru = |_f: usize| DichChan { co_chan: a_tru, d_ban: M3::IDENTITY, d_ngon: Some(M3::IDENTITY), huong_goi: TRUOC };
    let dich_nghi = |_f: usize| DichChan { co_chan: c, d_ban: b, d_ngon: Some(ng), huong_goi: TRUOC };
    let (phi_t, vuot_t) = xoan::giu_xoan(k, &mut cd, p.tru, &dich_tru)?;
    let (phi_n, vuot_n) = xoan::giu_xoan(k, &mut cd, p.nghi, &dich_nghi)?;
    cd.meta.insert("xoay_goi_giu_xoan_do".into(), format!("{:.3}", phi_t.max(phi_n)));
    cd.meta.insert("xoan_co_chan_con_vuot_do".into(), format!("{:.3}", vuot_t.max(vuot_n)));
    let tt: Vec<f64> = vec![0.0; p.n];
    tay_ts(k, &mut cd, &tt, &TAY_NGHI)?;
    Ok(cd)
}

/// Đặt bàn chân nghỉ (mũi trước 6 cm + `them`, ra ngoài 2 cm, góc nhón `goc`).
fn chan_nghi(k: &BoKhung, p: &Dung, them: f64, goc: f64, vao: f64) -> Result<BanChan, LoiDong> {
    let mui = mui_nghi(k, p.nghi)? + (0.06 + them) * TRUOC + (0.02 - vao) * dau_ben(p.nghi) * TRAI;
    ban_chan_tu_mui(k, p.nghi, &[mui], &[goc], &[1.0])
}

/// Chọn (thêm trước, nhón, dời vào trong) cho chân nghỉ để khoảng háng trung bình → cổ chân = gối `GOI_NGHI` (chia đôi 40 lần).
/// Nhón tới trần 35° mà vẫn ngoài tầm với (chân dạng rộng) thì dời đích ngang vào trong về phía chân trụ.
fn chon_chan_nghi(k: &BoKhung, p: &Dung, hang: V3) -> Result<BanChan, LoiDong> {
    let can = tam_chan(k, p.nghi, GOI_NGHI)?.min(0.995 * tam_chan(k, p.nghi, 0.0)?);
    let xa = |them: f64, goc: f64, vao: f64| Ok::<_, LoiDong>((chan_nghi(k, p, them, goc, vao)?.co_chan[0] - hang).length());
    let (them, goc, vao) = if xa(0.0, 0.0, 0.0)? > can {
        let (mut lo, mut hi) = (0.0, 35f64.to_radians());
        for _ in 0..40 {
            let g = 0.5 * (lo + hi);
            if xa(0.0, g, 0.0)? > can { lo = g } else { hi = g }
        }
        let mut vao = 0.0;
        if xa(0.0, hi, 0.0)? > can {
            let (mut lo, mut hi_v) = (0.0, 0.3);
            for _ in 0..40 {
                let m = 0.5 * (lo + hi_v);
                if xa(0.0, hi, m)? > can { lo = m } else { hi_v = m }
            }
            vao = hi_v;
        }
        (0.0, hi, vao)
    } else {
        let (mut lo, mut hi) = (0.0, 0.25);
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if xa(m, 0.0, 0.0)? < can { lo = m } else { hi = m }
        }
        (lo, 0.0, 0.0)
    };
    chan_nghi(k, p, them, goc, vao)
}

/// Một chu kỳ đứng nghỉ lặp kín; khoảng chạm chân trụ suốt clip, chân nghỉ các điểm chạm sàn.
pub fn dung_nghi(k: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
    ts.kiem(THAM_SO)?;
    can(k, crate::di_bo::CAN, "dung_nghi")?;
    let tru = if ts.lay(&THAM_SO[0]) < 0.5 { Ben::Trai } else { Ben::Phai };
    let nghi = if tru == Ben::Trai { Ben::Phai } else { Ben::Trai };
    let n = ((ts.lay(&THAM_SO[3]) * ts.fps).round() as usize).max(4);
    if n > 100_000 {
        return Err(LoiDong::ThamSoSai("dung_nghi: quá nhiều khung".into()));
    }
    let p = Dung { tru, nghi, s: dau_ben(tru), alpha: ts.lay(&THAM_SO[1]).to_radians(), a: ts.lay(&THAM_SO[2]), n, fps: ts.fps };
    let de = diem_de(k, tru)?;
    let dich = 0.5 * (de.got.vi_tri + de.de.vi_tri);
    let i_un = bat(k, theo_ben(nghi, TenVrm::LeftUpperLeg))?;
    let (mut d, mut cn) = (V3::ZERO, chan_nghi(k, &p, 0.0, 0.0, 0.0)?);
    let mut cd = dung(k, &p, d, &cn)?;
    for _ in 0..4 {
        let tb = |g: &dyn Fn(usize) -> V3| (0..n).map(g).sum::<V3>() / n as f64;
        let tt = tb(&|f| trong_tam_xap_xi(k, &cd, f));
        d += V3::new(dich.x - tt.x, 0.0, dich.z - tt.z);
        let hang = tb(&|f| the_gioi_d(k, &cd, f)[i_un].w_axis.truncate());
        cn = chon_chan_nghi(k, &p, hang)?;
        cd = dung(k, &p, d, &cn)?;
    }
    cd.lap = true;
    for (kh, v) in [("dong_tac", "\"dung_nghi\"".to_string()), ("ben_tru", format!("\"{}\"", if tru == Ben::Trai { "left" } else { "right" })),
                    ("tai_cho", "true".into()), ("quang_duong_chu_ky", "0.0".into())] {
        cd.meta.insert(kh.into(), v);
    }
    let nhon = cn.d_ban[0] != M3::IDENTITY;
    let mut cham: Vec<KhoangCham> = Vec::new();
    for (ben, diem) in [(tru, [DIEM_GOT, DIEM_DE, DIEM_DAU_NGON]), (nghi, [DIEM_GOT, DIEM_DE, DIEM_DAU_NGON])] {
        let co_ngon = tuy(k, theo_ben(ben, TenVrm::LeftToes)).is_some();
        for dm in diem {
            if (dm == DIEM_DAU_NGON && !co_ngon) || (ben == nghi && nhon && dm == DIEM_GOT) {
                continue;
            }
            cham.push(KhoangCham { ben, diem: dm, tu: 0, den: n - 1 });
        }
    }
    Ok(DongTacRa { cd, cham, moc: Vec::new() })
}
