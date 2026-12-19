//! Băm hình và đo thời gian từng khâu của `sua_tiep` — tách từ `mi_tiep_ho`.

use xuong_mat::kieu::HinhSua;

/// Băm FNV-1a theo bit (tên, kích, chỉ số, delta) — so trùng bit trước/sau khi tối ưu tốc độ.
pub(super) fn bam_hinh(sua: &[HinhSua]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut an = |x: u32| {
        for b in x.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for s in sua {
        s.ten.bytes().for_each(|b| an(u32::from(b)));
        s.kich.iter().for_each(|(n, m)| {
            an(n.chi_so() as u32);
            an(m.to_bits());
        });
        s.hinh.chi_so.iter().for_each(|&i| an(i));
        s.hinh.delta_khung.iter().flat_map(|d| d.iter()).for_each(|x| an(x.to_bits()));
    }
    h
}

/// Đo thời gian từng khâu (in khi có biến môi trường `XUONG_MI_DO`).
pub(super) struct Do(pub(super) Option<std::time::Instant>);

impl Do {
    pub(super) fn moi() -> Do {
        Do(std::env::var_os("XUONG_MI_DO").map(|_| std::time::Instant::now()))
    }
    pub(super) fn moc(&mut self, ten: &str, so_hinh: usize) {
        if let Some(t) = self.0 {
            eprintln!("  mi_tiep: {ten}: {:.1} ms (cộng dồn {so_hinh} hình)", t.elapsed().as_secs_f64() * 1e3);
            self.0 = Some(std::time::Instant::now());
        }
    }
}
