//! KIỂM ĐỘC LẬP DA-1.8: CoR có lỗi không? (1) ống giả vặn 180° và gập 90°: bán kính, đối xứng gương z→−z, LBS/DQS/CoR;
//! (2) Antonia: đối xứng tâm xoay CoR (gương x→−x) so với đối xứng của lưới; lệch T/P CoR theo từng tư thế (tắt phụ).
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_da_1_8 -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::antonia;
use xuong_da::kieu::{tao, CachGan, GanCor};
use xuong_do_da::cong::gan_tu_the;
use xuong_do_da::doi_xung::{bang_doi, lech_trai_phai};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

fn gan_theo(c: CachGan, nv: &NhanVat) -> Box<dyn GanDa> {
    let mut g: Box<dyn GanDa> = if c == CachGan::Cor { Box::new(GanCor::default()) } else { tao(c) };
    g.chuan_bi(nv);
    g
}

const BA: [(CachGan, &str); 3] = [(CachGan::Lbs, "LBS"), (CachGan::Dqs, "DQS"), (CachGan::Cor, "CoR")];

/// Ma trận da: xương `>= 1` cùng xoay `r` quanh đầu xương 1 (xương 0 đứng yên).
fn ma_tran(nv: &NhanVat, r: Mat4) -> Vec<Mat4> {
    let j = nv.khung.dau(2);
    let m = Mat4::from_translation(j) * r * Mat4::from_translation(-j);
    (0..nv.khung.so_xuong()).map(|i| if i >= 2 { m } else { Mat4::IDENTITY }).collect()
}

/// (bán kính nhỏ nhất quanh trục x qua khớp, số đỉnh trộn) trên các đỉnh có trọng số xương >= 1 trong (0,05; 0,95).
fn do_ong(nv: &NhanVat, ra: &[Vec3]) -> (f32, usize) {
    let (j, da) = (nv.khung.dau(2), nv.da.as_ref().unwrap());
    let (mut rmin, mut n) = (f32::INFINITY, 0);
    for (i, p) in ra.iter().enumerate() {
        let (xs, ws) = da.hang(i);
        let w: f32 = xs.iter().zip(ws).filter(|(x, _)| **x >= 2).map(|(_, w)| *w).sum();
        if w > 0.05 && w < 0.95 {
            n += 1;
            rmin = rmin.min(((p.y - j.y).powi(2) + p.z * p.z).sqrt());
        }
    }
    (rmin, n)
}

#[test]
#[ignore = "nặng: ống vặn và gập, chạy tay --release -- --ignored"]
fn a_ong_van_va_gap() {
    let nv = xuong_kieu::kieu::gia::nhan_vat_gia(16, 41);
    println!("A xương: {:?}", nv.khung.xuong.iter().map(|x| (x.ten.clone(), x.cha)).collect::<Vec<_>>());
    println!("A khung {} xương; đầu xương 1 = {:?}; bán kính ống {:?}", nv.khung.so_xuong(), nv.khung.dau(1), nv.dinh.iter().map(|p| ((p.y - 1.2).powi(2) + p.z * p.z).sqrt()).fold(0f32, f32::max));
    for (ten, r) in [("vặn 180°", Mat4::from_rotation_x(std::f32::consts::PI)), ("vặn 90°", Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)), ] {
        let m = ma_tran(&nv, r);
        for (c, tc) in BA {
            let g = gan_theo(c, &nv);
            let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
            g.gan(&m, &nv.dinh, &mut ra);
            let (rm, n) = do_ong(&nv, &ra);
            println!("A {ten} {tc}: {n} đỉnh trộn; bán kính nhỏ nhất quanh trục {rm:.4} m (nghỉ 0,0400)");
        }
    }
}

/// Antonia (54 xương, tắt phụ): CoR đối xứng không? Tâm xoay gương vs gương của lưới; lệch T/P CoR/LBS từng tư thế.
#[test]
#[ignore = "nặng: đối xứng CoR Antonia, chạy tay --release -- --ignored"]
fn b_antonia_doi_xung() {
    let nv = antonia();
    let doi = bang_doi(&nv.dinh, 1e-5);
    let cor = gan_theo(CachGan::Cor, &nv);
    let lbs = gan_theo(CachGan::Lbs, &nv);
    let mut c = GanCor::default();
    c.chuan_bi(&nv);
    let (mut co_cap, mut lech_tam, mut khac_co, mut lech_dinh, mut dem_lon) = (0, 0f32, 0, 0f32, 0);
    let mut xau: Vec<(f32, usize, usize)> = Vec::new();
    for (i, d) in doi.iter().enumerate() {
        let Some(j) = *d else { continue };
        let j = j as usize;
        co_cap += 1;
        let (a, b) = (c.tam.tam[i], c.tam.tam[j]);
        khac_co += (c.tam.co_tam[i] != c.tam.co_tam[j]) as u32;
        let l = (Vec3::new(-b.x, b.y, b.z) - a).length();
        lech_tam = lech_tam.max(l);
        dem_lon += (l > 1e-3) as u32;
        xau.push((l, i, j));
        lech_dinh = lech_dinh.max((Vec3::new(-nv.dinh[j].x, nv.dinh[j].y, nv.dinh[j].z) - nv.dinh[i]).length());
    }
    println!("B {co_cap} đỉnh có cặp gương; lệch gương của LƯỚI nghỉ lớn nhất {:.4} mm; lệch gương TÂM xoay lớn nhất {:.3} mm ({dem_lon} đỉnh > 1 mm); cặp khác co_tam {khac_co}", lech_dinh * 1e3, lech_tam * 1e3);
    xau.sort_by(|a, b| b.0.total_cmp(&a.0));
    let da = nv.da.as_ref().unwrap();
    for &(l, i, j) in xau.iter().take(40).step_by(8) {
        let (xs, ws) = da.hang(i);
        let top = xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map(|(x, w)| format!("{} {w:.2}", nv.khung.xuong[*x as usize].ten)).unwrap();
        println!("B xấu: đỉnh {i} {:?} ↔ {j}: lệch tâm {:.1} mm; tâm {:?} vs {:?}; xương chính {top}", nv.dinh[i], l * 1e3, c.tam.tam[i], c.tam.tam[j]);
    }
    let tat: Vec<u32> = (0..nv.dinh.len() as u32).collect();
    for t in bo_17(&nv).unwrap().iter().filter(|t| t.doi_xung) {
        let (dc, _, _) = gan_tu_the(&nv, cor.as_ref(), &[], t).unwrap();
        let (dl, _, _) = gan_tu_the(&nv, lbs.as_ref(), &[], t).unwrap();
        if t.ten == "vai_150" || t.ten == "vai_90" {
            let mut v: Vec<(f32, usize)> = (0..doi.len()).filter_map(|i| doi[i].map(|j| ((Vec3::new(-dc[j as usize].x, dc[j as usize].y, dc[j as usize].z) - dc[i]).length(), i))).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            for &(l, i) in v.iter().take(3) {
                let j = doi[i].unwrap() as usize;
                let (xs, ws) = nv.da.as_ref().unwrap().hang(i);
                let w: Vec<String> = xs.iter().zip(ws).map(|(x, w)| format!("{}:{w:.2}", nv.khung.xuong[*x as usize].ten)).collect();
                let tc = (c.tam.tam[i], c.tam.co_tam[i], c.tam.tam[j], c.tam.co_tam[j]);
                println!("B {} xấu: đỉnh {i}↔{j} lệch {:.2} mm; rest {:?}; w {w:?}; tâm {:?}/{} vs {:?}/{}; LBS lệch cặp này {:.3} mm", t.ten, l * 1e3, nv.dinh[i], tc.0, tc.1, tc.2, tc.3, (Vec3::new(-dl[j].x, dl[j].y, dl[j].z) - dl[i]).length() * 1e3);
            }
        }
        println!("B {}: lệch T/P CoR {:.3} mm | LBS {:.3} mm", t.ten, lech_trai_phai(&dc, &doi, &tat) * 1e3, lech_trai_phai(&dl, &doi, &tat) * 1e3);
    }
}
