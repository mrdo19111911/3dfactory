//! Tìm vì sao ô bàn chân / đùi ở ca ngoài mẫu "ngồi xổm nửa" đổi khi bật nguồn nep: dựng hình TẮT và BẬT, đặt tư
//! thế, liệt kê đỉnh của ô bị dời khác nhau giữa hai bộ, và các hình (nhóm khớp, mẫu, trọng số RBF) có độ dời ở đó.

use std::collections::HashSet;
use xuong_do_da::cong::{chuan_bi_vung, gan_tu_the};
use xuong_hinh_sua::kich::kich_mot;
use xuong_hinh_sua::kieu::{BoHinhSua, TOI_DA_TAM};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::XuongPhu;

/// Đỉnh của ô (nhóm tam giác đếm + đỉnh mỏm + đỉnh đoạn V/r).
fn dinh_o(nv: &NhanVat, v: &xuong_do_da::kieu::VungKhop) -> HashSet<u32> {
    let vd = chuan_bi_vung(nv, v);
    let mut s: HashSet<u32> = vd.tam_nhom.iter().flatten().copied().collect();
    s.extend(vd.dinh_mom.iter().copied());
    s.extend(xuong_do_da::vung::dinh_doan(nv, v.xuong, v.tu, v.den));
    s
}

/// In các hình có trọng số > 1e-4 và có độ dời trên tập đỉnh `o`.
pub fn in_hinh(nv: &NhanVat, bo: &BoHinhSua, m: &[Mat4], o: &HashSet<u32>, nhan: &str) {
    let mut w = [0.0f64; TOI_DA_TAM];
    for n in &bo.nhom {
        n.rbf.trong_so_ap(&kich_mot(m, &n.khop), &mut w);
        for (i, mau) in n.mau.iter().enumerate().filter(|(i, x)| x.co_hinh() && w[*i].abs() > 1e-4) {
            let cham: Vec<f32> = mau.chi_so.iter().zip(&mau.delta).filter(|(v, _)| o.contains(v)).map(|(_, d)| d.length()).collect();
            if !cham.is_empty() {
                let mx = cham.iter().copied().fold(0.0, f32::max);
                println!("    {nhan} khop {} mau {} w {:.4} dinh_o {} |delta|max {:.2} mm (tong dinh hinh {})", nv.khung.xuong[n.khop.xuong].ten, mau.ten, w[i], cham.len(), mx * 1e3, mau.chi_so.len());
            }
            let _ = i;
        }
    }
}

pub fn ro_ri(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], t: &xuong_do_da::tu_the_chuan::TuTheChuan, tat: &BoHinhSua, bat: &BoHinhSua) {
    let lbs = |bo: &BoHinhSua| -> Box<dyn GanDa> {
        let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Lbs);
        g.chuan_bi(nv);
        Box::new(xuong_hinh_sua::GanHinhSua::moi(g, bo.clone(), nv))
    };
    let (a, _, m) = gan_tu_the(nv, lbs(tat).as_ref(), phu, t).unwrap();
    let (b, _, _) = gan_tu_the(nv, lbs(bat).as_ref(), phu, t).unwrap();
    for v in &t.vung {
        let o = dinh_o(nv, v);
        let doi: Vec<u32> = o.iter().copied().filter(|&i| a[i as usize].distance(b[i as usize]) > 1e-6).collect();
        println!("RO o {}: dinh o {} | dinh khac tat/bat {} | lech max {:.3} mm", nv.khung.xuong[v.xuong].ten, o.len(), doi.len(),
            doi.iter().map(|&i| a[i as usize].distance(b[i as usize])).fold(0.0, f32::max) * 1e3);
        if !doi.is_empty() {
            let d: HashSet<u32> = doi.into_iter().collect();
            in_hinh(nv, tat, &m, &d, "tat");
            in_hinh(nv, bat, &m, &d, "bat");
        }
    }
}
