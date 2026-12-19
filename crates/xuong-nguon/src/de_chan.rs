//! Đế bàn chân lấy từ hình học thật của lưới nghỉ (yêu cầu DONG-8.1: `ke_hoach/yeu_cau/dong_gui_nguon.md`).
//!
//! Hệ glTF (y lên, sàn = mặt y = const). Chỉ CỘNG THÊM: không đụng `BoKhung`/`KetQuaDung`.
//! Luật chung (không hằng số theo model):
//! - Đỉnh bàn chân = đỉnh có xương TRỘI (trọng số da lớn nhất) là `foot` hoặc `toes` VRM của bên đó.
//! - Trục dọc u = hướng foot→toe (đầu toes; thiếu toes thì đuôi foot) chiếu lên mặt sàn; trục ngang n vuông góc u
//!   trong mặt sàn, hướng về mặt phẳng giữa thân (x = 0).
//! - Đế = đỉnh bàn chân cao không quá `TI_LE_DE` × chiều cao bàn chân kể từ đỉnh thấp nhất.
//! - Gót = đế có u ≤ 0 (sau đầu foot = mắt cá); mũi = đế có u ≥ u của đầu toes (thiếu toes: `TI_LE_MUI` × dài foot).
//!   Mỗi phần lấy đỉnh xa nhất về phía trong / phía ngoài theo n → 4 điểm là ĐỈNH LƯỚI THẬT (độ cao = độ cao đế tại đó).
//! - Đổi về hệ cục bộ foot bằng nghịch đảo ma trận nghỉ của foot.
//!
//! Một lượt thống kê + một lượt chọn điểm trên đỉnh, không cấp phát theo số đỉnh.

use crate::kieu::{KetQuaDung, LoiNguon};
use xuong_kieu::kieu::{NhanVat, TenVrm, Vec3};

/// Dải "sát sàn" = tỉ lệ này × chiều cao bàn chân (khoảng cao của tập đỉnh bàn chân). 12 %: đủ dày để gom cả
/// gót tròn lẫn mũi hơi cong lên, đủ mỏng để không lẫn mắt cá/cổ chân.
/// Quyết định của điều phối 2026-12-12: GIỮ 0,12. Bề ngang gót 53–59 mm gần bề ngang gót tì của bàn chân thật
/// (mô mềm bẹp xuống khi đứng); vùng cao ≤ 0,5 mm của lưới cứng chỉ rộng ~18 mm nên không dùng.
/// Nhạy trên Antonia bộ makima (bề ngang gót / mũi): 5 % → 41,9 / 65,9 mm; 12 % → 52,9 / 81,6 mm; 20 % → 60,2 / 85,1 mm.
pub const TI_LE_DE: f32 = 0.12;
/// Chỉ dùng khi khung thiếu xương toes: vùng mũi bắt đầu từ tỉ lệ này của độ dài foot theo trục dọc. Đây là ƯỚC LƯỢNG
/// theo tỉ lệ chiều dài bàn chân, chỉ có test lưới tổng hợp.
pub const TI_LE_MUI: f32 = 0.75;

/// Đế một bàn chân, hệ CỤC BỘ xương foot ở tư thế nghỉ của khung (gốc = đầu foot, mét).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeBanChan {
    pub got_trong: Vec3,
    pub got_ngoai: Vec3,
    pub mui_trong: Vec3,
    pub mui_ngoai: Vec3,
}

impl DeBanChan {
    /// Nửa bề ngang gót (m): nửa khoảng cách trong–ngoài, BỎ thành phần dọc trục Y cục bộ của foot (trục xương
    /// = hướng foot→toe) để chênh dọc giữa hai điểm không bị tính vào bề ngang.
    pub fn nua_ngang_got(&self) -> f32 {
        nua_ngang(self.got_trong, self.got_ngoai)
    }
    /// Nửa bề ngang mũi (m), cùng cách tính.
    pub fn nua_ngang_mui(&self) -> f32 {
        nua_ngang(self.mui_trong, self.mui_ngoai)
    }
}

fn nua_ngang(a: Vec3, b: Vec3) -> f32 {
    let d = a - b;
    0.5 * Vec3::new(d.x, 0.0, d.z).length()
}

/// Đế hai chân; `None` = khung thiếu xương bàn chân hoặc không có đỉnh nào thuộc bàn chân.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeHaiChan {
    pub trai: Option<DeBanChan>,
    pub phai: Option<DeBanChan>,
}

/// Cực trị: (khoảng cách ngang, điểm thế giới).
#[derive(Clone, Copy)]
struct Cuc(f32, Vec3);

/// Thông số một bên và bộ cực trị đang chạy.
struct Ben {
    foot: u32,
    toe: Option<u32>,
    dau: Vec3,
    u: Vec3,
    n: Vec3,
    u_mui: f32,
    y_min: f32,
    y_max: f32,
    got: [Cuc; 2],
    mui: [Cuc; 2],
}

impl Ben {
    fn moi(nv: &NhanVat, trai: bool) -> Option<Ben> {
        let k = &nv.khung;
        let (tf, tt) = if trai { (TenVrm::LeftFoot, TenVrm::LeftToes) } else { (TenVrm::RightFoot, TenVrm::RightToes) };
        let foot = k.vrm_xuong(tf)?;
        let toe = k.vrm_xuong(tt);
        let dau = k.dau(foot);
        let dich = toe.map_or_else(|| k.duoi(foot), |t| k.dau(t));
        let d = dich - dau;
        let ngang = Vec3::new(d.x, 0.0, d.z);
        let dai = ngang.length();
        if dai < 1e-6 {
            return None;
        }
        let u = ngang / dai;
        let mut n = Vec3::new(-u.z, 0.0, u.x);
        // Hướng về x = 0: ngược dấu x của đầu foot (đúng 0 thì coi bên trái ở +x).
        if n.x * if dau.x == 0.0 { if trai { 1.0 } else { -1.0 } } else { dau.x } > 0.0 {
            n = -n;
        }
        let u_mui = if toe.is_some() { dai } else { TI_LE_MUI * dai };
        let vo = Cuc(f32::NEG_INFINITY, Vec3::ZERO);
        let am = Cuc(f32::INFINITY, Vec3::ZERO);
        Some(Ben { foot: foot as u32, toe: toe.map(|t| t as u32), dau, u, n, u_mui, y_min: f32::INFINITY, y_max: f32::NEG_INFINITY, got: [vo, am], mui: [vo, am] })
    }

    fn so_huu(&self, b: u32) -> bool {
        b == self.foot || self.toe == Some(b)
    }

    fn cuc_tri(&mut self, p: Vec3) {
        let r = p - self.dau;
        let (uu, vv) = (r.dot(self.u), r.dot(self.n));
        let cap = |c: &mut [Cuc; 2]| {
            if vv > c[0].0 {
                c[0] = Cuc(vv, p);
            }
            if vv < c[1].0 {
                c[1] = Cuc(vv, p);
            }
        };
        if uu <= 0.0 {
            cap(&mut self.got);
        }
        if uu >= self.u_mui {
            cap(&mut self.mui);
        }
    }

    /// 4 điểm đã đổi về hệ cục bộ foot; thiếu vùng gót hoặc mũi → None.
    fn ket(&self, nv: &NhanVat) -> Option<DeBanChan> {
        let ok = |c: &[Cuc; 2]| c[0].0.is_finite() && c[1].0.is_finite();
        if !ok(&self.got) || !ok(&self.mui) {
            return None;
        }
        let m = nv.khung.xuong.get(self.foot as usize)?.nghi.inverse();
        let l = |c: Cuc| m.transform_point3(c.1);
        Some(DeBanChan { got_trong: l(self.got[0]), got_ngoai: l(self.got[1]), mui_trong: l(self.mui[0]), mui_ngoai: l(self.mui[1]) })
    }
}

/// Kiểm da CSR để mọi truy cập sau đó an toàn; hỏng → lỗi (không panic).
fn kiem_da(nv: &NhanVat) -> Result<(), LoiNguon> {
    let Some(da) = &nv.da else { return Ok(()) };
    let (n, b) = (nv.dinh.len(), nv.khung.xuong.len());
    if da.con_tro.len() != n + 1 {
        return Err(LoiNguon::SaiCo { vat: "da.con_tro (N+1)".into(), can: n + 1, co: da.con_tro.len() });
    }
    if da.xuong.len() != da.trong_so.len() {
        return Err(LoiNguon::SaiCo { vat: "da.trong_so".into(), can: da.xuong.len(), co: da.trong_so.len() });
    }
    if da.con_tro.windows(2).any(|c| c[0] > c[1]) || da.con_tro.last().is_some_and(|&e| e as usize > da.xuong.len()) {
        return Err(LoiNguon::KhongHoTro("da.con_tro giảm dần hoặc vượt số ô da".into()));
    }
    match da.xuong.iter().find(|&&x| x as usize >= b) {
        Some(x) => Err(LoiNguon::KhongHoTro(format!("da.xuong chứa xương {x} ngoài 0..{b}"))),
        None => Ok(()),
    }
}

/// Xương trội (trọng số lớn nhất, gặp trước thắng khi bằng) của đỉnh `i`; đã kiểm bởi `kiem_da`.
fn troi(da: &xuong_kieu::kieu::Da, i: usize) -> Option<u32> {
    let (xs, ws) = da.hang(i);
    let mut t: Option<(u32, f32)> = None;
    for (&x, &w) in xs.iter().zip(ws) {
        if t.is_none_or(|(_, tw)| w > tw) {
            t = Some((x, w));
        }
    }
    t.map(|(x, _)| x)
}

/// Đế hai chân từ lưới nghỉ + khung + da của `nv` (hệ glTF).
pub fn de_tu_nhan_vat(nv: &NhanVat) -> Result<DeHaiChan, LoiNguon> {
    kiem_da(nv)?;
    let (mut t, mut p) = (Ben::moi(nv, true), Ben::moi(nv, false));
    let Some(da) = &nv.da else { return Ok(DeHaiChan::default()) };
    for (i, q) in nv.dinh.iter().enumerate() {
        let Some(b) = troi(da, i) else { continue };
        for ben in [t.as_mut(), p.as_mut()].into_iter().flatten().filter(|s| s.so_huu(b)) {
            ben.y_min = ben.y_min.min(q.y);
            ben.y_max = ben.y_max.max(q.y);
        }
    }
    for (i, q) in nv.dinh.iter().enumerate() {
        let Some(b) = troi(da, i) else { continue };
        for ben in [t.as_mut(), p.as_mut()].into_iter().flatten().filter(|s| s.so_huu(b)) {
            if q.y <= ben.y_min + TI_LE_DE * (ben.y_max - ben.y_min) {
                ben.cuc_tri(*q);
            }
        }
    }
    Ok(DeHaiChan { trai: t.and_then(|s| s.ket(nv)), phai: p.and_then(|s| s.ket(nv)) })
}

/// Đế hai chân từ kết quả `dung::tu_newcharmorph` (không sửa `KetQuaDung`/`BoKhung`).
pub fn de_hai_chan(kq: &KetQuaDung) -> Result<DeHaiChan, LoiNguon> {
    de_tu_nhan_vat(&kq.nv)
}

#[cfg(test)]
#[path = "de_chan_thu.rs"]
mod thu;
#[cfg(test)]
#[path = "de_chan_vang.rs"]
pub(crate) mod vang;
