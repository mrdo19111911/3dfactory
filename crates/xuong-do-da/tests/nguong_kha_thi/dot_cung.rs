//! Bộ gắn da "đốt cứng": mỗi đỉnh đi CỨNG theo xương nặng nhất của nó (không trộn, không xương phụ).
//! Mốc "không biến dạng" của hình học: không bù thể tích, không bẹp do trộn — chỉ còn bẹp/lật/xuyên do ghép đốt cứng.
use xuong_kieu::kieu::*;

#[derive(Default)]
pub struct DotCung {
    chu: Vec<u32>,
}

impl GanDa for DotCung {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        let da = nv.da.as_ref().expect("cần da");
        self.chu = (0..nv.dinh.len())
            .map(|v| {
                if v >= da.so_dinh() {
                    return u32::MAX;
                }
                let (x, w) = da.hang(v);
                x.iter().zip(w).max_by(|a, b| a.1.total_cmp(b.1)).map_or(u32::MAX, |(x, _)| *x)
            })
            .collect();
    }

    fn gan(&self, m: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        for (v, p) in dinh_nghi.iter().enumerate() {
            ra[v] = match self.chu.get(v) {
                Some(&b) if b != u32::MAX => m[b as usize].transform_point3(*p),
                _ => *p,
            };
        }
    }
}

pub fn dot_cung(nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g = DotCung::default();
    g.chuan_bi(nv);
    Box::new(g)
}
