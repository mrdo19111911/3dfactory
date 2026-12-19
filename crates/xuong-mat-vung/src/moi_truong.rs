//! Trường dời của 14 núm môi ở w = 1 (MouthClose là hình sửa phối hợp với jawOpen, xem `moi_khep`).
//!
//! Luật chống xuyên: chuyển động làm hai môi XA nhau (UpperUp, LowerDown, Funnel, Roll) được tách theo phần môi `t`;
//! chuyển động có thể đưa hai môi VÀO nhau (Shrug, Press, Pucker, Left/Right) là hàm trơn của VỊ TRÍ (u, s) không
//! qua `t`, độ dốc < 1, nên hai mặt môi cách nhau g chỉ xích lại < g — không cắt nhau. Press nén theo |s| với
//! nén 0 ngay tại đường khép.

use crate::kieu::{LoiMat, NutArkit, Vec3};
use crate::moi_dung::mat_na_elip;
use crate::moi_cuon::cuon_moi;
use crate::moi_kieu::{em, HinhMoi, ThamSoMoi};

/// Hình dáng một bên: ~0 ở u = −0,15, đủ 1 trong [0,2; 0,85], về ~0 ở u = 1,2 (khoé = 1). Bên phải: đổi dấu u.
pub fn mot_ben(u: f32) -> f32 {
    em((u + 0.15) / 0.35) * em((1.2 - u) / 0.35)
}

/// Mọi mảng theo đỉnh của `h` phải dài bằng `dinh` (lỗi thay vì panic).
pub fn kiem_hinh(h: &HinhMoi, dinh: &[Vec3]) -> Result<(), LoiMat> {
    let n = dinh.len();
    let dai = [h.u.len(), h.s.len(), h.t.len(), h.tren.len(), h.da.len(), h.vung.len(), h.m.len(), h.d_khep.len(), h.ke.so_dinh()];
    if let Some(&co) = dai.iter().find(|&&d| d != n) {
        return Err(LoiMat::KichThuoc { vat: "hình môi (theo đỉnh)".into(), can: n, co });
    }
    if let Some(&i) = [h.khoe[0], h.khoe[1], h.giua_tren, h.giua_duoi].iter().find(|&&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "mốc môi".into(), can: i as usize + 1, co: n });
    }
    Ok(())
}

/// Delta w = 1 của núm `nut` (độ dài = số đỉnh; tham số `h.ts`). Núm không thuộc 14 núm ở đây → toàn 0.
pub fn truong(h: &HinhMoi, dinh: &[Vec3], nut: NutArkit) -> Result<Vec<Vec3>, LoiMat> {
    kiem_hinh(h, dinh)?;
    Ok(truong_dung(h, dinh, nut, &h.ts))
}

fn truong_dung(h: &HinhMoi, dinh: &[Vec3], nut: NutArkit, ts: &ThamSoMoi) -> Vec<Vec3> {
    use NutArkit::*;
    let [ex, ey, ez] = h.truc;
    let ben = |trai: bool, i: usize| mot_ben(if trai { h.u[i] } else { -h.u[i] });
    let moi = |f: &dyn Fn(usize) -> Vec3| -> Vec<Vec3> { (0..h.u.len()).map(|i| if h.m[i] > 0.0 { f(i) } else { Vec3::ZERO }).collect() };
    match nut {
        MouthUpperUpLeft | MouthUpperUpRight => {
            let trai = nut == MouthUpperUpLeft;
            moi(&|i| ey * (ts.len_tren * h.m[i] * h.t[i] * ben(trai, i)))
        }
        MouthLowerDownLeft | MouthLowerDownRight => {
            let trai = nut == MouthLowerDownLeft;
            moi(&|i| -ey * (ts.xuong_duoi * h.m[i] * (1.0 - h.t[i]) * ben(trai, i)))
        }
        MouthShrugUpper => moi(&|i| ey * (ts.shrug * h.m[i] * (1.0 - em(-h.s[i] / ts.suy_shrug)))),
        MouthShrugLower => (0..h.u.len()).map(|i| ey * (ts.shrug * mat_na_cam(h, i, ts) * (1.0 - em(h.s[i] / ts.suy_shrug)))).collect(),
        MouthLeft => moi(&|i| ex * (ts.ngang * h.m[i])),
        MouthRight => moi(&|i| -ex * (ts.ngang * h.m[i])),
        MouthPucker => moi(&|i| {
            let u = h.u[i].clamp(-1.0, 1.0);
            -ex * (ts.chu * h.m[i] * u) + ez * (0.5 * ts.chu * h.m[i] * (1.0 - u * u).powi(2))
        }),
        MouthPressLeft | MouthPressRight => {
            let trai = nut == MouthPressLeft;
            moi(&|i| {
                let k = h.m[i] * ben(trai, i);
                let nen = h.s[i].signum() * em(h.s[i].abs() / ts.nen_press) * h.tu_do.get(i).copied().unwrap_or(1.0);
                -ey * (ts.press * k * nen) - ez * (0.6 * ts.press * k)
            })
        }
        MouthFunnel => moi(&|i| pheu(h, i, ts)),
        MouthRollUpper | MouthRollLower => cuon_moi(h, dinh, nut == MouthRollUpper, &[1.0]).swap_remove(0),
        _ => vec![Vec3::ZERO; h.u.len()],
    }
}

/// Mặt nạ kéo dài xuống cằm cho ShrugLower (nửa dưới dùng bán trục `doc_cam_w`).
fn mat_na_cam(h: &HinhMoi, i: usize, ts: &ThamSoMoi) -> f32 {
    let doc = if h.s[i] < 0.0 { ts.doc_cam_w } else { ts.doc_w };
    h.vung[i] * mat_na_elip(h.u[i] * 0.5 * h.rong, h.s[i], h.rong, doc, ts)
}

/// Phễu, phần mở theo cao |s|: đủ trong `PHEU_S0` × cao gờ môi giữa (|s| của `giua_tren`/`giua_duoi`, theo môi),
/// giảm êm trên đoạn `PHEU_S1` × cao gờ về `PHEU_DA` (da trên/dưới môi đỏ đi theo ít). Mở đủ cả cột cũ làm da
/// cách đường miệng ~2 × cao gờ (nếp gờ môi, tam giác nghiêng ~45°) bị trượt dọc gắt theo u ở mép lỗ (√ dốc vô hạn)
/// → lật (một bên, vì cách chia tam giác hai bên không gương nhau). Lỗ do mép môi quyết định nên không đổi.
const PHEU_S0: f32 = 0.6;
const PHEU_S1: f32 = 1.0;
const PHEU_DA: f32 = 0.4;

/// Phễu: mở khe giữa thành lỗ elip (cao `pheu`, nửa rộng `pheu_u`), đẩy môi ra trước, thu khoé.
fn pheu(h: &HinhMoi, i: usize, ts: &ThamSoMoi) -> Vec3 {
    let [ex, ey, ez] = h.truc;
    let u = h.u[i];
    let b = (1.0 - (u / ts.pheu_u).powi(2)).max(0.0).sqrt();
    let psi = 1.0 - 0.5 * em(h.d_khep[i] / (0.18 * h.rong));
    let m = h.m[i];
    let s = h.s[i];
    let go = h.s.get(if s > 0.0 { h.giua_tren } else { h.giua_duoi } as usize).map_or(0.0, |x| x.abs()).max(1e-6);
    let cao = 1.0 - (1.0 - PHEU_DA) * em((s.abs() - PHEU_S0 * go) / (PHEU_S1 * go));
    let mo = ey * (0.5 * ts.pheu * m * b * psi * cao * (2.0 * h.t[i] - 1.0));
    let u2 = u.clamp(-1.0, 1.0);
    mo + ez * (0.045 * h.rong * m * (1.0 - u2 * u2)) - ex * (0.072 * h.rong * m * u2)
}

#[cfg(test)]
#[path = "moi_truong_thu.rs"]
mod thu;
