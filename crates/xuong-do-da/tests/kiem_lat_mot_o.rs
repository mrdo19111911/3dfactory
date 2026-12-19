//! KIỂM ĐỘC LẬP đếm lật một lần (`cong::gan_lat`): (b) bảng chuyển chủ + 3 luật gán, (c) phá thử, (d) bảo toàn 17 tư
//! thế × 3 cấu hình, (e) ô nào giảm lật và lật đi đâu. Chỉ ĐO/in; assert ở bất biến cứng.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_lat_mot_o -- --nocapture --test-threads=1`.
mod chung_cong;
#[path = "kiem_lat_mot_o/co_so.rs"]
mod co_so;

use co_so::*;
use std::collections::BTreeMap;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;

fn chay(nv: &NhanVat, cap: CapCong, bat: bool) -> KetQuaCong {
    chay_cong_k(nv, &chung_cong::lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong { lat_mot_o: bat, ..Default::default() })
}

/// Các ô của kq thuộc tư thế `t`, theo thứ tự.
fn cua<'a>(kq: &'a KetQuaCong, t: &str) -> Vec<&'a KetQuaTuThe> {
    kq.o.iter().filter(|o| o.tu_the == t).collect()
}

fn dat_voi(o: &KetQuaTuThe, lat: u32) -> bool {
    o.truot.iter().all(|t| t == "lat") && o.nguong.lat_max.is_none_or(|m| lat <= m)
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn b_chuyen_chu_nam_tay() {
    for (cfg, nv) in cau_hinh() {
        let (nvk, tts) = dung(&nv);
        let tt = tts.iter().find(|t| t.ten == "nam_tay").unwrap();
        let kq = chay(&nv, CapCong::P, true);
        let o = cua(&kq, "nam_tay");
        let n = tt.vds.len();
        assert_eq!(o.len(), n);
        let h = hop(&tt.vds);
        let lat = lat_set(&nvk, &tt.m, &tt.moi, &h);
        let ch: Vec<_> = ['A', 'B', 'C', 'D'].iter().map(|r| chu(&nvk, &tt.vds, *r)).collect();
        let mut dem = vec![[0u32; 5]; n]; // tắt, A, B, C, D
        let mut bang: BTreeMap<(String, String, String, String), u32> = BTreeMap::new();
        let mut khong_b = 0;
        let ten_o = |j: Option<usize>| j.map_or("(không ô)".to_string(), |j| ten(&nvk, tt.vds[j].vung.xuong));
        for t in &lat {
            for (j, vd) in tt.vds.iter().enumerate() {
                dem[j][0] += vd.tam_nhom.contains(t) as u32;
            }
            for r in 0..4 {
                if let Some(j) = ch[r][t] {
                    dem[j][r + 1] += 1;
                }
            }
            khong_b += ch[1][t].is_none() as u32;
            let k = (ten(&nvk, xuong_chu(&nvk, t)), ten_o(ch[0][t]), ten_o(ch[1][t]), ten_o(ch[2][t]));
            *bang.entry(k).or_default() += 1;
        }
        println!("===== {cfg}: nắm tay, {} tam giác lật khác nhau trong hợp (luật B không ô: {khong_b})", lat.len());
        println!("  ô                 tắt    A    B    C    D  ngưỡng | đạt(tắt,A,B,C,D)");
        let mut dat = [0usize; 5];
        let tat_dat = |j: usize| (0..5).map(|r| dat_voi(o[j], dem[j][r])).collect::<Vec<_>>();
        for j in 0..n {
            let d = tat_dat(j);
            (0..5).for_each(|r| dat[r] += d[r] as usize);
            if dem[j].iter().any(|&x| x > 0) || !d[0] || !d[1] {
                println!("  {:<16} {:>4} {:>4} {:>4} {:>4} {:>4}  {:?} | {:?}", ten_o(Some(j)), dem[j][0], dem[j][1], dem[j][2], dem[j][3], dem[j][4], o[j].nguong.lat_max, d);
            }
        }
        println!("  Σ theo ô: tắt {} · A {} · B {} · C {} · D {}", (0..n).map(|j| dem[j][0]).sum::<u32>(), (0..n).map(|j| dem[j][1]).sum::<u32>(),
                 (0..n).map(|j| dem[j][2]).sum::<u32>(), (0..n).map(|j| dem[j][3]).sum::<u32>(), (0..n).map(|j| dem[j][4]).sum::<u32>());
        println!("DO {cfg}_ODAT_nam_tay /{n}: tắt(chỉ vì lật, các lý do khác như bật) {} · A {} · B {} · C {} · D {}", dat[0], dat[1], dat[2], dat[3], dat[4]);
        println!("  bảng chuyển chủ (xương trọng số lớn nhất | luật A | luật B | luật C): số tam giác lật");
        for ((x, a, b, c), s) in &bang {
            let ghi = if a != b || a != c { "  ← KHÁC" } else { "" };
            println!("    {x:<14} | {a:<14} | {b:<14} | {c:<14} : {s}{ghi}");
        }
        // ngón cái: tam giác lật có xương chủ thuộc ngón cái mà luật A giao cho ô không phải ngón cái, và ngược lại
        let la_cai = |s: &str| s.contains("thumb");
        let (mut cai, mut cai_di, mut lai_cai) = (0, 0, 0);
        for t in &lat {
            let (xc, a) = (ten(&nvk, xuong_chu(&nvk, t)), ten_o(ch[0][t]));
            cai += la_cai(&xc) as u32;
            cai_di += (la_cai(&xc) && !la_cai(&a)) as u32;
            lai_cai += (!la_cai(&xc) && la_cai(&a)) as u32;
        }
        println!("DO {cfg}_cai: lật có xương chủ ngón cái {cai}; luật A giao sang ô KHÔNG phải ngón cái {cai_di}; xương khác nhưng về ô ngón cái {lai_cai}");
    }
}

/// Phần còn nguyên nghĩa của `d_bao_toan_va_e_lot`: cờ TẮT phải trùng đường cũ đo độc lập, từng ô (P và N), 17 tư thế × 3 cấu hình.
#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn d2_tat_bang_duong_cu() {
    for (cfg, nv) in cau_hinh() {
        let (nvk, tts) = dung(&nv);
        let (tp, tn) = (chay(&nv, CapCong::P, false), chay(&nv, CapCong::N, false));
        let (mut pos, mut tong_cu, mut tong_tat) = (0, 0u32, 0u32);
        for t in &tts {
            for j in 0..t.vds.len() {
                let (a, a2, cu) = (&tp.o[pos + j], &tn.o[pos + j], lat_cu(&nvk, t, j));
                assert_eq!(a.chi_so.lat, cu, "{cfg} {}/{}: tắt ≠ đường cũ đo độc lập", t.ten, a.vung);
                assert_eq!(a2.chi_so.lat, cu, "{cfg} {}/{}: N tắt ≠ đường cũ", t.ten, a.vung);
                tong_cu += cu;
                tong_tat += a.chi_so.lat;
            }
            pos += t.vds.len();
        }
        println!("DO {cfg}: Σ lật tắt {tong_tat} = Σ đường cũ {tong_cu}");
    }
}

/// Số lật đường cũ của ô `j` đo độc lập: mặt nạ lật trên `tam_nhom` của ô.
fn lat_cu(nvk: &NhanVat, t: &Tt, j: usize) -> u32 {
    xuong_do_da::lat::dem_lat(nvk, &t.m, &t.moi, &t.vds[j].tam_nhom)
}
