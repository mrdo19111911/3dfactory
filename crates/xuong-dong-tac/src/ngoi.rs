//! Ngồi xuống ghế cao h → giữ → đứng lên (+ biến thể giữ ngồi lặp kín). Đáy chậu chạm mặt ghế h ± 5 mm, bàn chân
//! không trượt, trọng tâm trên đế chân tới lúc chạm ghế khi hình học khung cho phép (không thì phần dư được đo, ghi
//! meta `trong_tam_ngoai_de_mm`).
//!
//! Đáy chậu (`day_chau`) = trung điểm hai khớp háng (đầu UpperLeg) hạ `DC_TI_LE` × dài đùi theo trục đứng của hông.
//! Đáy chậu đi từ chỗ đứng tới chỗ ngồi (y = h, sau cổ chân lui(p) × dài đùi) theo dạng trơn S(p); hai bàn chân đặt
//! yên chỗ nghỉ (IK). Tổng góc chúi λ: khung chậu ngả `PHAN_HONG`·λ (≤ `HONG_TOI_DA`), phần còn lại chia cho
//! spine/chest/upperChest theo giới hạn gập; cổ + đầu ngửa bù ½λ. λ(p), tay đưa trước α(p), lùi hông lui(p) lập MỘT lần
//! cho cả clip (`lam::ke_hoach`). Lúc giữ: thân về `LAMBDA_NGOI` và tay về nghỉ theo bướu gia tốc bị chặn rồi trở lại;
//! đứng lên = đảo thời gian của ngồi xuống.

mod dung;
mod lam;
mod tam;

use std::f64::consts::PI;

use crate::kieu::{
    bat, can, dau_nghi, theo_ben, tuy, Ben, BoKhung, BoSinhDongTac, ChuyenDong, DongTacRa, KhoangCham, LoiDong, MoTaThamSo,
    Ngoi, TenVrm, ThamSo, DIEM_DAU_NGON, DIEM_DE, DIEM_GOT, LEN, V3,
};
use dung::{chuan_bi, dat_khung, dat_tay};
use lam::{buou, gia_toc_tran, ke_hoach};

/// Đáy chậu dưới trung điểm khớp háng = tỉ lệ này × dài đùi.
pub const DC_TI_LE: f64 = 0.2;
/// Hông (khung chậu) ngả trước tối đa (rad); phần λ vượt giới hạn gập thân dồn cho hông, và hông nhận `PHAN_HONG` λ.
pub const HONG_TOI_DA: f64 = 30.0 * PI / 180.0;
pub const PHAN_HONG: f64 = 0.25;
/// Thân chúi khi đã ngồi yên (rad).
pub const LAMBDA_NGOI: f64 = 5.0 * PI / 180.0;

const THAM_SO: &[MoTaThamSo] = &[
    MoTaThamSo { ten: "cao_ghe", nho: 0.40, lon: 0.55, mac_dinh: 0.45, don_vi: "m" },
    MoTaThamSo { ten: "giay_xuong", nho: 0.8, lon: 3.0, mac_dinh: 1.5, don_vi: "s" },
    MoTaThamSo { ten: "giay_giu", nho: 0.0, lon: 5.0, mac_dinh: 1.0, don_vi: "s" },
    MoTaThamSo { ten: "giay_len", nho: 0.8, lon: 3.0, mac_dinh: 1.5, don_vi: "s" },
    MoTaThamSo { ten: "giu_lap", nho: 0.0, lon: 1.0, mac_dinh: 0.0, don_vi: "bật/tắt" },
    // Trần tay đưa trước (so với thân). Mặc định 180 = KHÔNG trần thêm (tương đương None): tay chỉ bị chặn bởi giới
    // hạn khớp vai và tầm với ngang (≤ 160°) — bản đạt ngưỡng trọng tâm. 90 = "tay tự nhiên" (ngang vai).
    MoTaThamSo { ten: "tay_truoc_toi_da", nho: 0.0, lon: 180.0, mac_dinh: 180.0, don_vi: "độ (180 = không trần)" },
];

impl BoSinhDongTac for Ngoi {
    fn ten(&self) -> &'static str {
        "ngoi"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        crate::di_bo::CAN
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO)?;
        ngoi(khung, ts)
    }
}

/// Dạng trơn C² trên [0, 1].
fn s5(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (10.0 + u * (6.0 * u - 15.0))
}

/// Đáy chậu (thế giới) ở khung `f` — xem doc đầu file.
pub fn day_chau(k: &BoKhung, cd: &ChuyenDong, f: usize) -> Result<V3, LoiDong> {
    let w = crate::kieu::the_gioi_d(k, cd, f);
    let (l, r) = (bat(k, TenVrm::LeftUpperLeg)?, bat(k, TenVrm::RightUpperLeg)?);
    let h = bat(k, TenVrm::Hips)?;
    let len = crate::kieu::delta(k, cd, f, h) * LEN;
    Ok(0.5 * (w[l].w_axis.truncate() + w[r].w_axis.truncate()) - len * dc(k)?)
}

fn dc(k: &BoKhung) -> Result<f64, LoiDong> {
    let (u, l) = (bat(k, TenVrm::LeftUpperLeg)?, bat(k, TenVrm::LeftLowerLeg)?);
    Ok(DC_TI_LE * (dau_nghi(k, l) - dau_nghi(k, u)).length())
}

/// Clip ngồi; mốc "cham_ghe", "roi_ghe" (giây) trong `moc`. Biến thể `giu_lap`: chỉ đoạn ngồi giữ, lặp kín.
pub fn ngoi(k: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
    ts.kiem(THAM_SO)?;
    can(k, crate::di_bo::CAN, "ngoi")?;
    let v: Vec<f64> = THAM_SO.iter().map(|m| ts.lay(m)).collect();
    let khung = |g: f64| (g * ts.fps).round() as usize;
    let (nx, ng, nl) = (khung(v[1]).max(2), khung(v[2]), khung(v[3]).max(2));
    if nx + ng + nl > 100_000 {
        return Err(LoiDong::ThamSoSai("ngoi: quá nhiều khung".into()));
    }
    let d = chuan_bi(k, v[0])?;
    let kh = ke_hoach(k, &d, nx, nl, ts.fps, v[5].to_radians())?;
    let lap = v[4] >= 0.5;
    let n = if lap { ng.max(4) } else { nx + ng + nl + 1 };
    let mut cd = ChuyenDong::nghi(k, n, ts.fps as f32, "ngoi");
    let lui1 = kh.lui_tai(1.0);
    let dat = |cd: &mut ChuyenDong, f: usize, p: f64, lam: f64, lui: f64, tay: f64, bot: f64| -> Result<(), LoiDong> {
        dat_khung(k, cd, &d, f, p, lam, lui, bot)?;
        dat_tay(k, cd, f, tay)
    };
    if lap {
        for f in 0..n {
            let t = 2.0 * PI * f as f64 / n as f64;
            dat(&mut cd, f, 1.0, LAMBDA_NGOI + 2f64.to_radians() * (0.5 - 0.5 * t.cos()), lui1, 0.0, 0.0)?;
        }
    } else {
        for f in 0..=nx {
            let p = f as f64 / nx as f64;
            dat(&mut cd, f, p, kh.lam(p), kh.lui_tai(p), kh.tay(p), kh.bot(p))?;
        }
        // Giữ: thân về LAMBDA_NGOI, tay về nghỉ, đầu về bù chuẩn theo bướu có gia tốc thân ≤ trần (giữ ngắn thì chỉ về được một phần).
        // Đầu xoay = λ/2 + bớt: lúc giữ bớt về 0 theo cùng tỉ lệ r với thân nên đầu đổi (½ + bớt/Δ)·ve, cũng bị chặn.
        let (lc, tc, bc) = (kh.lam(1.0), kh.tay(1.0), kh.bot(1.0));
        let du = lc - LAMBDA_NGOI;
        let he = if du.abs() > 1e-9 { (0.5 + bc / du.abs()).max(1.0) } else { 1.0 };
        let ve = du.signum() * du.abs().min(gia_toc_tran(ts.fps) * (ng * ng) as f64 / 16.0 / he);
        let r = if du.abs() > 1e-9 { ve / du } else { 1.0 };
        for j in 1..ng {
            let b = buou(j as f64 / ng as f64);
            dat(&mut cd, nx + j, 1.0, lc - ve * b, lui1, tc * (1.0 - b), bc * (1.0 - r * b))?;
        }
        for j in 0..=nl {
            let q = 1.0 - j as f64 / nl as f64; // tiến độ đảo
            dat(&mut cd, nx + ng + j, q, kh.lam(q), kh.lui_tai(q), kh.tay(q), kh.bot(q))?;
        }
    }
    let thieu = if lap { 0.0 } else { kh.thieu_mm };
    cd.lap = lap;
    for (kh, x) in [("dong_tac", "\"ngoi\"".to_string()), ("cao_ghe", format!("{:?}", v[0])), ("giu_lap", lap.to_string()),
                    ("tai_cho", "true".into()), ("quang_duong_chu_ky", "0.0".into())] {
        cd.meta.insert(kh.into(), x);
    }
    if kh.a > 0.0 && !lap {
        cd.meta.insert("tay_truoc_max_do".into(), format!("{:.1}", kh.a.to_degrees()));
    }
    if thieu > 0.0 {
        // Không che: hình học khung không cho trọng tâm vào đế với ràng buộc hiện có (xem `lam`).
        cd.meta.insert("trong_tam_ngoai_de_mm".into(), format!("{thieu:.1}"));
    }
    let mut cham = Vec::new();
    for ben in [Ben::Trai, Ben::Phai] {
        let ngon = tuy(k, theo_ben(ben, TenVrm::LeftToes)).is_some();
        for dm in [DIEM_GOT, DIEM_DE, DIEM_DAU_NGON] {
            if dm != DIEM_DAU_NGON || ngon {
                cham.push(KhoangCham { ben, diem: dm, tu: 0, den: n - 1 });
            }
        }
    }
    // Giữ lặp: mọi khung đều ở p = 1 (đáy chậu đã tì mặt ghế h) nên chạm ghế = khung 0, rời ghế = khung cuối (còn ngồi).
    let (m_cham, m_roi) = if lap { (0, n - 1) } else { (nx, nx + ng) };
    let moc = vec![("cham_ghe".into(), m_cham as f64 / ts.fps), ("roi_ghe".into(), m_roi as f64 / ts.fps)];
    Ok(DongTacRa { cd, cham, moc })
}
