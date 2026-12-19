# Hai ham luat A da bo khoi kiem_lat_mot_o.rs (2026-12-14)

Goc: `crates/xuong-do-da/tests/kiem_lat_mot_o.rs` dong 91-194 (103 dong, ke ca dong trong 125 va 195 la 105 dong). Ban goc ca tep: `kiem_lat_mot_o.rs` cung thu muc nay. Helper `pha.rs` (65 dong) chuyen kem: `kiem_lat_mot_o/pha.rs`. Khoi phuc: dan lai vao truoc doan 'Phan con nguyen nghia' va khoi phuc `#[path="kiem_lat_mot_o/pha.rs"] mod pha;` + `use std::collections::{BTreeMap, HashMap};`.

```rust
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

```
