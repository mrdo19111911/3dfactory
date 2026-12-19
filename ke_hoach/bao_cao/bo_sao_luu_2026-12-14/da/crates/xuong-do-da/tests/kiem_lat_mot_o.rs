//! KIỂM ĐỘC LẬP đếm lật một lần (`cong::gan_lat`): (b) bảng chuyển chủ + 3 luật gán, (c) phá thử, (d) bảo toàn 17 tư
//! thế × 3 cấu hình, (e) ô nào giảm lật và lật đi đâu. Chỉ ĐO/in; assert ở bất biến cứng.
//! Chạy: `cargo test -p xuong-do-da --release --test kiem_lat_mot_o -- --nocapture --test-threads=1`.
mod chung_cong;
#[path = "kiem_lat_mot_o/co_so.rs"]
mod co_so;
#[path = "kiem_lat_mot_o/pha.rs"]
mod pha;

use co_so::*;
use std::collections::{BTreeMap, HashMap};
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

#[test]
#[ignore = "luật A đã thay bằng luật D, xem kiem_dem_mot_o"]
fn c_pha_thu_antonia() {
    let mut loi = 0;
    for (cfg, nv) in cau_hinh() {
        let (nvk, tts) = dung(&nv);
        println!("===== {cfg}: phá thử");
        let tim = |tt: &Tt, s: &str| tt.vds.iter().position(|v| ten(&nvk, v.vung.xuong) == s);
        let nam = tts.iter().find(|t| t.ten == "nam_tay").unwrap();
        let mut dich: Vec<(&Tt, usize)> = Vec::new();
        for ngon in ["f_index.01", "f_middle.01", "f_ring.01", "f_pinky.01", "thumb.01"] {
            for ben in ["L", "R"] {
                match tim(nam, &format!("{ngon}.{ben}")) {
                    Some(j) => dich.push((nam, j)),
                    None => println!("  thiếu ô {ngon}.{ben}"),
                }
            }
        }
        for t in tts.iter().filter(|t| t.ten != "nam_tay") {
            for (j, v) in t.vds.iter().enumerate() {
                let s = ten(&nvk, v.vung.xuong);
                if dich.len() < 12 && !s.contains("f_") && !s.contains("thumb") && !s.contains("hand") && !v.tam_nhom.is_empty() {
                    dich.push((t, j));
                }
            }
        }
        for (tt, j) in dich {
            println!("  [{}]", tt.ten);
            loi += pha::pha(&nvk, tt, j, "sát nhất", false);
            loi += pha::pha(&nvk, tt, j, "sát nhất, chủ=ô", true);
        }
    }
    assert_eq!(loi, 0, "phá thử có lỗi");
}

#[test]
#[ignore = "luật A đã thay bằng luật D, xem kiem_dem_mot_o (so với tham chiếu luật A; phần 'tắt = đường cũ' còn ở d2_tat_bang_duong_cu)"]
fn d_bao_toan_va_e_lot() {
    for (cfg, nv) in cau_hinh() {
        let (nvk, tts) = dung(&nv);
        let (tp, bp) = (chay(&nv, CapCong::P, false), chay(&nv, CapCong::P, true));
        let (tn, bn) = (chay(&nv, CapCong::N, false), chay(&nv, CapCong::N, true));
        assert_eq!((tp.o.len(), bp.o.len()), (tp.o.len(), tts.iter().map(|t| t.vds.len()).sum()));
        let mut pos = 0;
        let mut danh_sach: Vec<String> = Vec::new();
        let (mut tong_bat, mut tong_hop) = (0u32, 0usize);
        let (mut nhan_ngưỡng, mut max_ng) = (0, 0u32);
        for t in &tts {
            let n = t.vds.len();
            let h = hop(&t.vds);
            let l = lat_set(&nvk, &t.m, &t.moi, &h);
            let ca = chu(&nvk, &t.vds, 'A');
            let mut den: HashMap<usize, u32> = HashMap::new();
            for x in &l {
                *den.entry(ca[x].unwrap()).or_default() += 1;
            }
            let mut s = 0;
            for j in 0..n {
                let (a, b) = (&tp.o[pos + j], &bp.o[pos + j]);
                let (a2, b2) = (&tn.o[pos + j], &bn.o[pos + j]);
                assert_eq!((&a.tu_the, &a.vung), (&t.ten, &ten(&nvk, t.vds[j].vung.xuong)));
                let cu = lat_cu(&nvk, t, j);
                assert_eq!(a.chi_so.lat, cu, "{cfg} {}/{}: tắt ≠ đường cũ đo độc lập", t.ten, a.vung);
                assert_eq!(a2.chi_so.lat, cu, "N tắt");
                assert_eq!(b2.chi_so.lat, b.chi_so.lat, "N bật ≠ P bật (lật không phụ thuộc cấp)");
                let mong = den.get(&j).copied().unwrap_or(0);
                assert_eq!(b.chi_so.lat, mong, "{cfg} {}/{}: bật ≠ tham chiếu luật A độc lập", t.ten, a.vung);
                assert!(b.chi_so.lat <= a.chi_so.lat, "bật > tắt");
                assert_eq!(ChiSo { lat: 0, ..a.chi_so.clone() }, ChiSo { lat: 0, ..b.chi_so.clone() });
                s += b.chi_so.lat;
                max_ng = max_ng.max(b.nguong.lat_max.unwrap_or(0));
                if b.chi_so.lat < a.chi_so.lat {
                    // lật của ô j đi đâu
                    let mut di: BTreeMap<String, u32> = BTreeMap::new();
                    for x in t.vds[j].tam_nhom.iter().filter(|x| l.contains(*x)) {
                        let k = ca[x].unwrap();
                        if k != j {
                            *di.entry(ten(&nvk, t.vds[k].vung.xuong)).or_default() += 1;
                        }
                    }
                    let nh: Vec<String> = di.keys().map(|k| {
                        let q = t.vds.iter().position(|v| ten(&nvk, v.vung.xuong) == *k).unwrap();
                        let (oq, bq) = (&tp.o[pos + q], &bp.o[pos + q]);
                        if bq.chi_so.lat > 0 && bq.nguong.lat_max.is_some_and(|m| bq.chi_so.lat <= m) {
                            nhan_ngưỡng += 1;
                        }
                        format!("{k}(lật {}→{}, ngưỡng {:?}, {}→{})", oq.chi_so.lat, bq.chi_so.lat, bq.nguong.lat_max,
                                if oq.truot.is_empty() { "đạt" } else { "trượt" }, if bq.truot.is_empty() { "đạt" } else { "trượt" })
                    }).collect();
                    danh_sach.push(format!("    {}/{}: lật {}→{} ({}→{}); lật đi: {:?}; ô nhận: {}", t.ten, a.vung, a.chi_so.lat, b.chi_so.lat,
                        if a.truot.is_empty() { "đạt" } else { "trượt" }, if b.truot.is_empty() { "đạt" } else { "trượt" }, di, nh.join(" | ")));
                }
            }
            assert_eq!(s as usize, l.len(), "{cfg} {}: Σ bật ≠ số lật khác nhau trong hợp", t.ten);
            tong_bat += s;
            tong_hop += l.len();
            pos += n;
        }
        println!("===== {cfg}: 17 tư thế: Σ bật {tong_bat} = hợp {tong_hop}; tắt trùng đường cũ độc lập từng ô; N=P về lật");
        println!("  ngưỡng lật lớn nhất mọi ô: {max_ng}; số ô nhận (lật > 0 nhưng ≤ ngưỡng): {nhan_ngưỡng}");
        println!("  ô GIẢM lật ({}):", danh_sach.len());
        danh_sach.iter().for_each(|d| println!("{d}"));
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
