//! Chấm một lưới ở một tư thế bằng chính thước cổng (`xuong_do_da::cong::do_mot_o` + ngưỡng ô): số ô đạt,
//! tổng mức vượt ngưỡng (chuẩn hoá) để so hai ứng viên, và luật "KHÔNG LÀM XẤU" (`te_hon`): mọi chỉ số của mọi ô,
//! kể cả chỉ số không có ngưỡng ở ô đó, không được tệ hơn lưới gốc (tắt) quá `ti_le` (có sàn tuyệt đối).

use crate::kieu::Vec3;
use xuong_do_da::cong::{do_mot_o, VungDo};
use xuong_do_da::kieu::{ChiSo, Nguong};
use xuong_do_da::nguong::kiem;
use xuong_kieu::kieu::{Mat4, NhanVat};

/// Mức cho phép tệ đi: b tệ hơn a nếu |lệch của b| > |lệch của a|·ti_le + sàn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bien {
    pub ti_le: f64,
    /// Sàn cho |V/V0 − 1| và |r/r0 − 1|.
    pub san_v: f64,
    /// Sàn cho lồi/lõm (mm).
    pub san_mm: f64,
    /// Sàn cho |cạnh max − 1|, |1 − cạnh min|.
    pub san_canh: f64,
}

impl Default for Bien {
    fn default() -> Self {
        Bien { ti_le: 1.05, san_v: 0.001, san_mm: 0.05, san_canh: 0.005 }
    }
}

/// Danh sách chỉ số của `b` tệ hơn `a` quá biên (rỗng = không làm xấu). Số đếm: tăng VÀ > a·ti_le.
/// Chỉ số NaN ở a bỏ qua; NaN ở b (a hữu hạn) tính là tệ.
pub fn te_hon(a: &ChiSo, b: &ChiSo, bn: &Bien) -> Vec<&'static str> {
    let mut r = Vec::new();
    let mut lech = |ten, x: f64, y: f64, san: f64| {
        if x.is_finite() && !(y.is_finite() && y <= x * bn.ti_le + san) {
            r.push(ten);
        }
    };
    lech("V", (a.v_v0 as f64 - 1.0).abs(), (b.v_v0 as f64 - 1.0).abs(), bn.san_v);
    lech("r", (1.0 - a.r_r0 as f64).max(0.0), (1.0 - b.r_r0 as f64).max(0.0), bn.san_v);
    lech("loi", (a.loi_mm as f64).max(0.0), (b.loi_mm as f64).max(0.0), bn.san_mm);
    lech("lom", (-a.lom_mm as f64).max(0.0), (-b.lom_mm as f64).max(0.0), bn.san_mm);
    lech("canh_max", (a.canh_max as f64 - 1.0).max(0.0), (b.canh_max as f64 - 1.0).max(0.0), bn.san_canh);
    lech("canh_min", (1.0 - a.canh_min as f64).max(0.0), (1.0 - b.canh_min as f64).max(0.0), bn.san_canh);
    for (ten, x, y) in [("lat", a.lat, b.lat), ("xuyen", a.xuyen_them, b.xuyen_them), ("nep", a.nep_moi, b.nep_moi), ("gian2", a.gian2, b.gian2), ("bep", a.bep05, b.bep05)] {
        if y > x && y as f64 > x as f64 * bn.ti_le {
            r.push(ten);
        }
    }
    r
}

/// Có ô nào của `b` tệ hơn ô tương ứng của `a`.
pub fn co_o_te(a: &[ChiSo], b: &[ChiSo], bn: &Bien) -> bool {
    a.iter().zip(b).any(|(x, y)| !te_hon(x, y, bn).is_empty())
}

/// Mức vượt ngưỡng (0 = đạt), chuẩn hoá theo ngưỡng — chỉ để so hai ứng viên.
pub fn vuot(c: &ChiSo, n: &Nguong) -> f64 {
    let d = |x: f32, m: f32| ((x - m) as f64 / (m.abs() as f64).max(1.0)).max(0.0);
    let mut s = 0.0;
    s += n.v_min.map_or(0.0, |m| ((m - c.v_v0) as f64 / 0.05).max(0.0)) + n.v_max.map_or(0.0, |m| ((c.v_v0 - m) as f64 / 0.05).max(0.0));
    s += n.r_min.map_or(0.0, |m| ((m - c.r_r0) as f64 / 0.05).max(0.0));
    for (x, m) in [(c.lat, n.lat_max), (c.xuyen_them, n.xuyen_max), (c.nep_moi, n.nep_max), (c.gian2, n.gian2_max), (c.bep05, n.bep05_max)] {
        s += m.map_or(0.0, |m| d(x as f32, m as f32));
    }
    s += n.canh_max_max.map_or(0.0, |m| d(c.canh_max, m)) + n.canh_min_min.map_or(0.0, |m| ((m - c.canh_min) as f64 / m as f64).max(0.0));
    s += n.loi_max_mm.map_or(0.0, |m| d(c.loi_mm, m)) + n.lom_min_mm.map_or(0.0, |m| d(-c.lom_mm, -m));
    if c.v_v0.is_finite() { s } else { 1e9 }
}

/// Một tư thế đã đặt: ma trận thế giới, ma trận da, vùng đo + ngưỡng từng ô.
pub struct Dat {
    pub tg: Vec<Mat4>,
    pub m: Vec<Mat4>,
    pub vd: Vec<VungDo>,
    pub ng: Vec<Nguong>,
}

impl Dat {
    /// Chỉ số mọi ô của lưới `x`.
    pub fn do_het(&self, nv: &NhanVat, x: &[Vec3]) -> Vec<ChiSo> {
        self.vd.iter().map(|vd| do_mot_o(nv, vd, &self.m, &self.tg, x)).collect()
    }

    /// (số ô đạt, tổng mức vượt, danh sách trượt từng ô) từ chỉ số đã đo.
    pub fn diem_tu(&self, cs: &[ChiSo]) -> (usize, f64, Vec<Vec<String>>) {
        let tr: Vec<Vec<String>> = cs.iter().zip(&self.ng).map(|(c, n)| kiem(c, n)).collect();
        let tong = cs.iter().zip(&self.ng).map(|(c, n)| vuot(c, n)).sum();
        (tr.iter().filter(|t| t.is_empty()).count(), tong, tr)
    }

    /// (số ô đạt, tổng mức vượt, danh sách trượt từng ô) của lưới `x`.
    pub fn diem(&self, nv: &NhanVat, x: &[Vec3]) -> (usize, f64, Vec<Vec<String>>) {
        self.diem_tu(&self.do_het(nv, x))
    }
}

/// a tốt hơn b: nhiều ô đạt hơn, hoặc bằng ô mà vượt ít hơn.
pub fn tot_hon(a: (usize, f64), b: (usize, f64)) -> bool {
    a.0 > b.0 || (a.0 == b.0 && a.1 < b.1 - 1e-9)
}
